//! The web frontend's storage bridge (ADR-0010).
//!
//! Inside the Tauri desktop shell the webview persists through the native
//! store over IPC (`window.__TAURI__`, exposed by `withGlobalTauri`). In the
//! browser PWA there is no bridge, work lives in the session only, until
//! the browser store lands (ADR-0002/0003, deferred).

use serde::Deserialize;
use wasm_bindgen::closure::Closure;
use wasm_bindgen::prelude::*;
use wasm_bindgen_futures::{spawn_local, JsFuture};

/// The startup answer from the desktop shell: the same data
/// `persist::load_session` would use natively.
#[derive(Debug, Default, Deserialize)]
pub struct InitState {
    pub history: Vec<epher_core::HistoryEntry>,
    pub replay: Vec<String>,
    pub language: Option<String>,
    pub theme: Option<String>,
    /// The display preferences (ADR-0043), resolved by the shell from the
    /// store's settings. Subscribed like the language and the theme
    /// (ADR-0010 amendment, 2026-11-28): the startup init and every
    /// store-changed state carry them. A shell from before the amendment
    /// sends none, and that reads as the defaults.
    #[serde(default)]
    pub display: epher_core::DisplayPrefs,
    /// The shared session snapshot (ADR-0010 amendment): the bindings
    /// saved by whichever CLI/REPL/TUI/desktop frontend ran last.
    pub session: std::collections::HashMap<String, epher_core::Value>,
}

/// The script file the OS handed the desktop launch (double-click on a
/// `.epher` file, ADR-0069): the shell kept it until the webview asked.
/// The shell's answer carries the file's display name too, but nothing
/// in the frontend reads it (the staged entry takes the content only;
/// this struct never crosses back into JS), so the field is not
/// modeled here and serde ignores the extra JSON key.
#[derive(Debug, Default, Deserialize)]
pub struct OpenFile {
    pub content: String,
}

/// Which persistence backend this frontend instance can reach.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Bridge {
    /// Browser PWA: no persistence.
    None,
    /// Tauri desktop shell: the Native Store over IPC.
    Tauri,
}

impl Bridge {
    /// `window.__TAURI__` is the desktop shell's marker.
    pub fn detect() -> Self {
        if let Some(window) = web_sys::window() {
            let marker = JsValue::from_str("__TAURI__");
            let present = js_sys::Reflect::get(&window, &marker)
                .map(|v| !v.is_undefined() && !v.is_null())
                .unwrap_or(false);
            if present {
                return Bridge::Tauri;
            }
        }
        Bridge::None
    }

    /// Load history, replay lines, and the language preference.
    pub async fn init(self) -> Result<InitState, String> {
        let value = self
            .invoke("init", &JsValue::UNDEFINED)
            .await
            .map_err(js_err)?;
        serde_wasm_bindgen::from_value(value).map_err(|e| e.to_string())
    }

    /// Ask the desktop shell for the script file the launch opened (a
    /// double-clicked `.epher` file, ADR-0069). The shell holds the file
    /// until this call consumes it, so a launch-time open is never lost
    /// to a listener that was not registered yet. The browser build has
    /// no shell: always `None`.
    pub async fn take_open_file(self) -> Option<OpenFile> {
        if self != Bridge::Tauri {
            return None;
        }
        let value = self
            .invoke("take_open_file", &JsValue::UNDEFINED)
            .await
            .ok()?;
        if value.is_null() || value.is_undefined() {
            return None;
        }
        serde_wasm_bindgen::from_value(value).ok()
    }

    /// Subscribe to `.epher` files opened while the app runs (macOS
    /// document-open events, ADR-0069): each arrives as the file's
    /// contents.
    pub fn listen_open_script(cb: impl Fn(String) + 'static) {
        let Some(window) = web_sys::window() else {
            return;
        };
        let tauri_marker = JsValue::from_str("__TAURI__");
        let Ok(tauri) = js_sys::Reflect::get(&window, &tauri_marker) else {
            return;
        };
        if tauri.is_undefined() || tauri.is_null() {
            return;
        }
        let Ok(event_api) = js_sys::Reflect::get(&tauri, &JsValue::from_str("event")) else {
            return;
        };
        let Ok(listen_fn) = js_sys::Reflect::get(&event_api, &JsValue::from_str("listen")) else {
            return;
        };
        let Ok(listen_fn) = listen_fn.dyn_into::<js_sys::Function>() else {
            return;
        };
        let handler = Closure::wrap(Box::new(move |ev: JsValue| {
            if let Ok(payload) = js_sys::Reflect::get(&ev, &JsValue::from_str("payload")) {
                if let Ok(content) = serde_wasm_bindgen::from_value::<String>(payload) {
                    cb(content);
                }
            }
        }) as Box<dyn FnMut(JsValue)>);
        let _ = listen_fn.call2(
            &event_api,
            &JsValue::from_str("open-script"),
            handler.as_ref(),
        );
        handler.forget();
    }

    /// Subscribe to the desktop shell's `store-changed` broadcasts
    /// (ADR-0010 amendment): every write to the native store; this
    /// window's own or another frontend's (TUI, REPL, one-shot CLI),
    /// arrives as the fresh [`InitState`], and the caller applies it.
    /// The payload is the same shape as `init`'s answer.
    pub fn listen_store_changed(cb: impl Fn(InitState) + 'static) {
        let Some(window) = web_sys::window() else {
            return;
        };
        let tauri_marker = JsValue::from_str("__TAURI__");
        let Ok(tauri) = js_sys::Reflect::get(&window, &tauri_marker) else {
            return;
        };
        if tauri.is_undefined() || tauri.is_null() {
            return;
        }
        let Ok(event_api) = js_sys::Reflect::get(&tauri, &JsValue::from_str("event")) else {
            return;
        };
        let Ok(listen_fn) = js_sys::Reflect::get(&event_api, &JsValue::from_str("listen")) else {
            return;
        };
        let Ok(listen_fn) = listen_fn.dyn_into::<js_sys::Function>() else {
            return;
        };
        let handler = Closure::wrap(Box::new(move |ev: JsValue| {
            if let Ok(payload) = js_sys::Reflect::get(&ev, &JsValue::from_str("payload")) {
                if let Ok(state) = serde_wasm_bindgen::from_value::<InitState>(payload) {
                    cb(state);
                }
            }
        }) as Box<dyn FnMut(JsValue)>);
        let _ = listen_fn.call2(
            &event_api,
            &JsValue::from_str("store-changed"),
            handler.as_ref(),
        );
        handler.forget();
    }

    /// Fire-and-forget saves: the UI already showed the prepared message;
    /// a late failure is surfaced through the status region.
    pub fn save_function(self, name: &str, source: &str) {
        let args =
            serde_wasm_bindgen::to_value(&SaveArgs { name, source }).unwrap_or(JsValue::UNDEFINED);
        self.spawn("save_function", args);
    }

    pub fn save_constant(self, name: &str, source: &str) {
        let args =
            serde_wasm_bindgen::to_value(&SaveArgs { name, source }).unwrap_or(JsValue::UNDEFINED);
        self.spawn("save_constant", args);
    }

    pub fn save_script(self, name: &str, source: &str) {
        let args =
            serde_wasm_bindgen::to_value(&SaveArgs { name, source }).unwrap_or(JsValue::UNDEFINED);
        self.spawn("save_script", args);
    }

    pub fn save_history(self, history: &[epher_core::HistoryEntry]) {
        let args =
            serde_wasm_bindgen::to_value(&HistoryArgs { history }).unwrap_or(JsValue::UNDEFINED);
        self.spawn("save_history", args);
    }

    /// Ask the desktop shell to speak a status text through the OS
    /// screen reader (issue #345): on the macOS shell the webview
    /// cannot carry live-region or focus announcements to VoiceOver
    /// (wry has no macOS accessibility code), so the answer rides the
    /// platform channel instead. Fire-and-forget like the saves: the
    /// news is already on screen, the announcement is for the ear.
    /// Browser builds have no shell: no-op.
    pub fn announce_shell(text: &str) {
        if Bridge::detect() != Bridge::Tauri {
            return;
        }
        let args =
            serde_wasm_bindgen::to_value(&AnnounceArgs { text }).unwrap_or(JsValue::UNDEFINED);
        Bridge::Tauri.spawn("announce", args);
    }

    /// Tell the shell the last applied state parsed into this app's
    /// types, so its save gate can open (ADR-0010 amendment,
    /// 2026-11-27). The shell refuses every save until this arrives:
    /// a webview that could not read the store (a web build from an
    /// older data format) must not overwrite it with a fresh session.
    /// Fire-and-forget; a refused save surfaces its own console error.
    /// Browser builds have no shell: no-op.
    pub fn confirm_init(self) {
        if self != Bridge::Tauri {
            return;
        }
        self.spawn("confirm_init", JsValue::UNDEFINED);
    }

    /// Persist the shared session snapshot (ADR-0010 amendment): the
    /// environment's bindings, user assignments and `ans`, so the next
    /// CLI/REPL/TUI/desktop frontend starts where this one left off.
    /// The bindings travel as an array of pairs, not the HashMap itself:
    /// serde_wasm_bindgen serializes HashMap as a JS Map, which the
    /// Linux webkitgtk IPC cannot transport (the save silently never
    /// arrived and setting/session.json was never written); an array of
    /// [name, value] pairs is plain JSON on every platform.
    pub fn save_session_state(
        self,
        bindings: &std::collections::HashMap<String, epher_core::Value>,
    ) {
        let pairs: Vec<(String, epher_core::Value)> = bindings
            .iter()
            .map(|(k, v)| (k.clone(), v.clone()))
            .collect();
        // The same struct shape as every other save command: a plain
        // object survives every IPC transport (the raw HashMap rendered
        // as a JS Map, which the Linux webkitgtk IPC drops; even a bare
        // array of pairs never arrived, so the struct is the safest
        // wire format).
        let args = serde_wasm_bindgen::to_value(&SessionArgs { bindings: pairs })
            .unwrap_or(JsValue::UNDEFINED);
        self.spawn("save_session", args);
    }

    pub fn save_language(self, code: &str) {
        let args = serde_wasm_bindgen::to_value(&CodeArgs { code }).unwrap_or(JsValue::UNDEFINED);
        self.spawn("save_language", args);
    }

    pub fn save_theme(self, name: &str) {
        let args = serde_wasm_bindgen::to_value(&ThemeArgs { name }).unwrap_or(JsValue::UNDEFINED);
        self.spawn("save_theme", args);
    }

    pub fn save_exact(self, exact: bool) {
        let args =
            serde_wasm_bindgen::to_value(&FlagArgs { flag: exact }).unwrap_or(JsValue::UNDEFINED);
        self.spawn("save_exact", args);
    }

    pub fn save_format(self, format: &str) {
        let args =
            serde_wasm_bindgen::to_value(&CodeArgs { code: format }).unwrap_or(JsValue::UNDEFINED);
        self.spawn("save_format", args);
    }

    pub fn save_separators(self, separators: bool) {
        let args = serde_wasm_bindgen::to_value(&FlagArgs { flag: separators })
            .unwrap_or(JsValue::UNDEFINED);
        self.spawn("save_separators", args);
    }

    /// Quit the desktop app (File → Quit). No response; the process
    /// ends before one could arrive.
    pub async fn quit(self) {
        let _ = self.invoke("quit", &JsValue::UNDEFINED).await;
    }

    /// Open an external URL (the brand link → epher.org) in the system
    /// browser. The desktop webview must not navigate away from the app
    ///, the calculator would be gone with no way back, so the click
    /// rides the shell's `open_url` command instead. The browser PWA
    /// never calls this: its anchor navigates like any link.
    pub fn open_external(self, url: &str) {
        let args = serde_wasm_bindgen::to_value(&OpenUrlArgs { url }).unwrap_or(JsValue::UNDEFINED);
        self.spawn("open_url", args);
    }

    /// File → Save script (ADR-0024): the desktop shell's native
    /// save dialog. `None` = the user cancelled (the UI stays silent);
    /// `Some(path)` is the file actually written.
    pub async fn save_file_dialog(
        self,
        content: &str,
        default_name: &str,
    ) -> Result<Option<String>, String> {
        let args = serde_wasm_bindgen::to_value(&SaveFileArgs {
            content,
            default_name,
        })
        .map_err(|e| e.to_string())?;
        let value = self
            .invoke("save_file_dialog", &args)
            .await
            .map_err(js_err)?;
        if value.is_null() || value.is_undefined() {
            return Ok(None);
        }
        serde_wasm_bindgen::from_value::<Option<String>>(value).map_err(|e| e.to_string())
    }

    /// File → Save PNG (ADR-0042): the desktop save dialog for the
    /// rasterized plot bytes, exactly like [`Self::save_file_dialog`] for
    /// text. `None` = the user cancelled (the UI stays silent).
    pub async fn save_png_dialog(
        self,
        data: &[u8],
        default_name: &str,
    ) -> Result<Option<String>, String> {
        let args = serde_wasm_bindgen::to_value(&SavePngArgs {
            data: data.to_vec(),
            default_name,
        })
        .map_err(|e| e.to_string())?;
        let value = self
            .invoke("save_png_dialog", &args)
            .await
            .map_err(js_err)?;
        if value.is_null() || value.is_undefined() {
            return Ok(None);
        }
        serde_wasm_bindgen::from_value::<Option<String>>(value).map_err(|e| e.to_string())
    }

    /// Can this desktop shell install the `epher` terminal command?
    /// (macOS only, ADR-0011.) The UI asks at startup.
    pub async fn cli_install_supported(self) -> Result<bool, String> {
        let value = self
            .invoke("cli_install_supported", &JsValue::UNDEFINED)
            .await
            .map_err(js_err)?;
        serde_wasm_bindgen::from_value(value).map_err(|e| e.to_string())
    }

    /// Does a working `epher` command already exist, whatever put it
    /// there (the install.sh script, Homebrew, or this app's own
    /// button)? The UI asks at startup to keep the install offer
    /// genuinely conditional.
    pub async fn cli_command_installed(self) -> Result<bool, String> {
        let value = self
            .invoke("cli_command_installed", &JsValue::UNDEFINED)
            .await
            .map_err(js_err)?;
        serde_wasm_bindgen::from_value(value).map_err(|e| e.to_string())
    }

    /// Install the `epher` terminal command. Ok carries a Fluent key;
    /// Err carries readable instructions to show.
    pub async fn install_cli(self) -> Result<String, String> {
        let value = self
            .invoke("install_cli", &JsValue::UNDEFINED)
            .await
            .map_err(js_err)?;
        serde_wasm_bindgen::from_value(value).map_err(|e| e.to_string())
    }

    fn spawn(self, cmd: &'static str, args: JsValue) {
        // The None variant has no shell to invoke: every `spawn` target
        // is shell IPC. Before the ADR-0094 guard worked, the PWA never
        // reached a save; its now-working clear exposed each call's
        // doomed `__TAURI__` probe as a console TypeError. No-op
        // instead: the browser builds persist through their own store.
        if self != Bridge::Tauri {
            return;
        }
        spawn_local(async move {
            if let Err(e) = self.invoke(cmd, &args).await {
                web_sys::console::error_1(&e);
            }
        });
    }

    async fn invoke(self, cmd: &str, args: &JsValue) -> Result<JsValue, JsValue> {
        let window = web_sys::window().ok_or_else(|| JsValue::from_str("no window"))?;
        let marker = JsValue::from_str("__TAURI__");
        let tauri = js_sys::Reflect::get(&window, &marker)?;
        let core = js_sys::Reflect::get(&tauri, &JsValue::from_str("core"))?;
        let invoke = js_sys::Reflect::get(&core, &JsValue::from_str("invoke"))?
            .dyn_into::<js_sys::Function>()?;
        let promise = invoke.call2(&invoke, &JsValue::from_str(cmd), args)?;
        JsFuture::from(promise.dyn_into::<js_sys::Promise>()?).await
    }
}

/// Render a JS error value as a readable message.
fn js_err(e: JsValue) -> String {
    e.as_string().unwrap_or_else(|| "IPC error".to_string())
}

#[derive(serde::Serialize)]
struct SaveArgs<'a> {
    name: &'a str,
    source: &'a str,
}

#[derive(serde::Serialize)]
struct AnnounceArgs<'a> {
    text: &'a str,
}

/// Invoke arguments are camelCase: the Tauri command macro renames
/// them back to snake_case Rust parameters (`defaultName` →
/// `default_name`). v0.4.13 sent `default_name` and every desktop save
/// dialog failed with "missing required key defaultName" (ADR-0026).
#[derive(serde::Serialize)]
#[serde(rename_all = "camelCase")]
struct SaveFileArgs<'a> {
    content: &'a str,
    default_name: &'a str,
}

#[derive(serde::Serialize)]
#[serde(rename_all = "camelCase")]
struct SavePngArgs<'a> {
    data: Vec<u8>,
    default_name: &'a str,
}

#[derive(serde::Serialize)]
struct OpenUrlArgs<'a> {
    url: &'a str,
}

#[derive(serde::Serialize)]
struct SessionArgs {
    bindings: Vec<(String, epher_core::Value)>,
}

#[derive(serde::Serialize)]
struct HistoryArgs<'a> {
    history: &'a [epher_core::HistoryEntry],
}

#[derive(serde::Serialize)]
struct CodeArgs<'a> {
    code: &'a str,
}

#[derive(serde::Serialize)]
struct ThemeArgs<'a> {
    name: &'a str,
}

#[derive(serde::Serialize)]
struct FlagArgs {
    flag: bool,
}

#[cfg(test)]
mod tests {
    use super::InitState;

    // A shell from before the ADR-0010 amendment of 2026-11-28 sends no
    // `display`: the webview reads the defaults, exactly as it opens on
    // an empty store, instead of failing the whole state (which would
    // have closed the save gate and left the app read-only).
    #[test]
    fn an_init_state_without_display_preferences_reads_the_defaults() {
        let json = r#"{"history":[],"replay":[],"language":null,"theme":null,"session":{}}"#;
        let state: InitState = serde_json::from_str(json).unwrap();
        assert_eq!(state.display, epher_core::DisplayPrefs::default());
    }

    #[test]
    fn an_init_state_carries_the_display_preferences() {
        let json = r#"{"history":[],"replay":[],"language":null,"theme":null,"session":{},
            "display":{"exact_fractions":false,"notation":"engineering","separators":true}}"#;
        let state: InitState = serde_json::from_str(json).unwrap();
        assert_eq!(
            state.display,
            epher_core::DisplayPrefs {
                exact_fractions: false,
                notation: epher_core::Notation::Engineering,
                separators: true,
            }
        );
    }
}
