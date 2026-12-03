//! `epher-mobile`: the one FFI facade the native apps call (ADR-0100).
//!
//! The iOS app (SwiftUI) and the Android app (Jetpack Compose) reach
//! `epher_core`, `epher_shell`, `epher_store`, `epher_guide` and
//! `epher_i18n` through this crate and nothing else. UniFFI generates the
//! Swift and Kotlin bindings from the signatures below; the generated
//! files live in `apps/ios` and `apps/android` and
//! `scripts/check-mobile-bindings` fails a change that did not regenerate
//! them. The crate is native only: every other frontend keeps calling the
//! same crates directly, and the web app is not a client of this facade.
//!
//! # Every exported call blocks
//!
//! UniFFI exports synchronous functions only, so a `Session` call runs on
//! the worker and returns when the actor answers, and a Store call holds
//! its lock for the duration. An app must therefore call from a background
//! executor, never from its UI main thread, or a slow evaluation freezes
//! the interface.
//!
//! # The session is confined to one thread
//!
//! `epher_core::Session` is `!Send`: `Env` carries `Rc<HashMap<..>>`,
//! `Rc<Cell<u64>>` and `Rc<Cell<u32>>` (`crates/core/src/lib.rs:219-230`),
//! and a session lends that environment out (`Session::env`). UniFFI 0.33
//! cannot export such an object. Its proc-macro surface has no unsendable
//! option: every exported object is asserted `Send + Sync` at macro
//! expansion (`uniffi_macros-0.33.0/src/object.rs:161-167`), because the
//! handle it lowers is an `Arc` the foreign language may clone and drop
//! from any thread (`uniffi_core-0.33.0/src/ffi/handle.rs`).
//!
//! So this facade does what ADR-0100 decides: it creates the session on a
//! thread of its own and every call that touches the session runs there.
//! The handle holds `Mutex<Sender<Job>>`, where a job is
//! `Box<dyn FnOnce(&mut Session) + Send>`. The `Session` is constructed
//! inside the worker and never leaves it. The `Send` bound is the proof,
//! not a comment: a job that captured a `Session`, an `Env`, an `Rc` or a
//! reference to any of them would fail to compile, so no reference-counted
//! core value can cross the boundary by construction. What crosses is the
//! reply: owned strings, numbers, records and `Arc`s of facade handles,
//! all of which are `Send + Sync`. The single worker also serialises
//! calls, the ordering the CLI and TUI get from owning one `Session`.
//!
//! The `epher_i18n` `Localizer` is the second value that cannot cross a
//! thread: it is neither `Send` nor `Sync`, because Fluent memoises
//! formatting in a `RefCell`. The facade does not confine it, it declines
//! to store it: [`Localizer`] carries only the locale choice, and a
//! bundle is built on the thread that composes a message and dropped
//! before the call returns. Messages are user actions, so the two catalog
//! parses are cheap; a cache would need a second confined worker for no
//! perceptible gain.
//!
//! A job that panics takes the worker with it: the panic unwinds
//! on the worker thread, the waiting caller sees
//! [`MobileError::SessionUnavailable`], and later calls fail the same way
//! instead of touching a half-updated session.

mod actor;
mod error;
mod graph;
mod guide;
mod localizer;
mod session;
mod shell;
mod store;

pub use error::MobileError;
pub use graph::{CurveShape, FillSide, Graph, GraphCurve, GraphPoint, TracePoint, ViewBox};
pub use guide::{guide_blocks, guide_chapters, GuideBlock, GuideSpan};
pub use localizer::{Localizer, LookupArgument};
pub use session::{Binding, DisplayPreferences, HistoryRow, ResultNotation, Session};
pub use shell::{classify, message, HandledCommand, PreparedCommand, ShellCommand};
pub use store::Store;

uniffi::setup_scaffolding!();
