use epher_store::{DocStore, FunctionDoc, MemoryStore, Storage};

#[test]
fn function_round_trips_through_memory() {
    let store = DocStore::new(MemoryStore::default());
    assert!(store.get_function("f").unwrap().is_none());
    store
        .put_function(&FunctionDoc {
            name: "f".into(),
            source: "def f(x) = x ^ 2".into(),
        })
        .unwrap();
    let f = store.get_function("f").unwrap().unwrap();
    assert_eq!(f.name, "f");
    assert_eq!(f.source, "def f(x) = x ^ 2");
    assert_eq!(store.list_functions().unwrap().len(), 1);
}

#[test]
fn settings_round_trip() {
    let store = DocStore::new(MemoryStore::default());
    assert!(store.get_setting("language").unwrap().is_none());
    store
        .set_setting("language", serde_json::json!("fr"))
        .unwrap();
    assert_eq!(
        store.get_setting("language").unwrap(),
        Some(serde_json::json!("fr"))
    );
}

#[test]
fn overwrite_is_last_write_wins() {
    let store = DocStore::new(MemoryStore::default());
    store
        .set_setting("theme", serde_json::json!("dark"))
        .unwrap();
    store
        .set_setting("theme", serde_json::json!("light"))
        .unwrap();
    assert_eq!(
        store.get_setting("theme").unwrap(),
        Some(serde_json::json!("light"))
    );
}

#[test]
fn removal_removes() {
    let store = DocStore::new(MemoryStore::default());
    store
        .put_function(&FunctionDoc {
            name: "f".into(),
            source: "def f(x) = x".into(),
        })
        .unwrap();
    store.storage().remove("function/f").unwrap();
    assert!(store.get_function("f").unwrap().is_none());
}

#[cfg(feature = "fs")]
mod fs_tests {
    use super::*;
    use epher_store::FsStore;

    #[test]
    fn fs_store_round_trips_human_readable_files() {
        let dir = tempfile::tempdir().unwrap();
        let store = DocStore::new(FsStore::new(dir.path()));
        store
            .put_function(&FunctionDoc {
                name: "f".into(),
                source: "def f(x) = x ^ 2".into(),
            })
            .unwrap();
        assert_eq!(
            store.get_function("f").unwrap().unwrap().source,
            "def f(x) = x ^ 2"
        );
        // the file exists on disk as readable JSON
        let file = dir.path().join("function/f.json");
        assert!(file.exists(), "expected {file:?} to exist");
        let raw = std::fs::read_to_string(&file).unwrap();
        assert!(raw.contains("def f(x) = x ^ 2"));
    }

    #[test]
    fn fs_store_overwrites_and_lists() {
        let dir = tempfile::tempdir().unwrap();
        let store = DocStore::new(FsStore::new(dir.path()));
        store
            .put_function(&FunctionDoc {
                name: "f".into(),
                source: "def f(x) = x".into(),
            })
            .unwrap();
        store
            .put_function(&FunctionDoc {
                name: "g".into(),
                source: "def g(x) = x + 1".into(),
            })
            .unwrap();
        let names: Vec<String> = store
            .list_functions()
            .unwrap()
            .into_iter()
            .map(|d| d.name)
            .collect();
        assert_eq!(names, vec!["f", "g"]);
        store
            .set_setting("language", serde_json::json!("es"))
            .unwrap();
        // settings don't leak into functions
        assert_eq!(store.list_functions().unwrap().len(), 2);
    }
}

mod persist_tests {
    use super::*;
    use epher_core::HistoryEntry;
    use epher_store::persist::{
        load_display_prefs, load_language, load_session, save_exact, save_format, save_function,
        save_history, save_language, save_script, save_separators, HISTORY_SETTING,
    };

    #[test]
    fn load_session_restores_history_and_functions() {
        let store = DocStore::new(MemoryStore::default());
        save_history(&store, &[HistoryEntry::from("x = 1  = 1")]).unwrap();
        save_function(&store, "f", "def f(x) = x ^ 2").unwrap();
        save_script(&store, "setup", "y = 10").unwrap();
        let mut session = load_session(&store).unwrap();
        assert_eq!(session.history().len(), 1);
        // saved function and script are live in the session
        assert_eq!(session.submit("f(3)"), "= 9");
        assert_eq!(session.submit("y + 1"), "= 11");
    }

    // ADR-0097: the stored form is an array of records, `out` omitted
    // when absent, and the list round-trips as records, not strings.
    #[test]
    fn history_saves_and_restores_round_trip() {
        let store = DocStore::new(MemoryStore::default());
        save_history(
            &store,
            &[
                HistoryEntry::new("a", Some("= 1".to_string())),
                HistoryEntry::new("graph x ^ 2", None),
            ],
        )
        .unwrap();
        assert_eq!(
            store.get_setting(HISTORY_SETTING).unwrap(),
            Some(serde_json::json!([
                {"expr": "a", "out": "= 1"},
                {"expr": "graph x ^ 2"}
            ])),
            "records, not display strings; no answer, no `out` key"
        );
        let session = load_session(&store).unwrap();
        let history = session.history();
        assert_eq!(history[0].expr, "a");
        assert_eq!(history[0].out.as_deref(), Some("= 1"));
        assert_eq!(history[1].out, None);
        // The rows still read as the transcript did.
        assert_eq!(history, ["a  = 1", "graph x ^ 2"]);
    }

    // ADR-0097: a list written before the ADR (plain display strings)
    // loads, each string parsed once at the door, and the next save
    // writes records, so the legacy form never returns.
    #[test]
    fn a_legacy_list_loads_and_the_next_save_writes_records() {
        let store = DocStore::new(MemoryStore::default());
        store
            .set_setting(
                HISTORY_SETTING,
                serde_json::json!(["a  = 1", "x = 10\ny  =  x + 5", "graph x ^ 2"]),
            )
            .unwrap();
        let session = load_session(&store).unwrap();
        let history = session.history();
        assert_eq!(history[0].expr, "a");
        assert_eq!(history[0].out.as_deref(), Some("= 1"));
        assert_eq!(
            history[1].expr, "x = 10\ny  =  x + 5",
            "a multi-line legacy entry stays whole, answerless (the old stripper's edge, once)"
        );
        assert_eq!(history[1].out, None);
        assert_eq!(history[2].out, None);
        assert_eq!(history, ["a  = 1", "x = 10\ny  =  x + 5", "graph x ^ 2"]);
        save_history(&store, session.history()).unwrap();
        assert_eq!(
            store.get_setting(HISTORY_SETTING).unwrap(),
            Some(serde_json::json!([
                {"expr": "a", "out": "= 1"},
                {"expr": "x = 10\ny  =  x + 5"},
                {"expr": "graph x ^ 2"}
            ])),
            "the next save migrates the file; no string survives"
        );
    }

    #[test]
    fn language_setting_round_trips() {
        let store = DocStore::new(MemoryStore::default());
        assert_eq!(load_language(&store).unwrap(), None);
        save_language(&store, "fr").unwrap();
        assert_eq!(load_language(&store).unwrap(), Some("fr".to_string()));
    }

    // The one reading door for the display preferences (ADR-0010
    // amendment, 2026-11-28; the settings are ADR-0043's): nothing
    // saved reads as the defaults, each saved setting applies, and a
    // notation spelled any other way than the two forced shapes reads
    // as Auto.
    #[test]
    fn display_preferences_resolve_from_the_three_settings() {
        let store = DocStore::new(MemoryStore::default());
        let prefs = load_display_prefs(&store);
        assert_eq!(
            prefs,
            epher_core::DisplayPrefs {
                exact_fractions: true,
                notation: epher_core::Notation::Auto,
                separators: false,
            },
            "nothing saved: exact fractions on, Auto notation, no separators"
        );
        save_exact(&store, false).unwrap();
        save_format(&store, "engineering").unwrap();
        save_separators(&store, true).unwrap();
        assert_eq!(
            load_display_prefs(&store),
            epher_core::DisplayPrefs {
                exact_fractions: false,
                notation: epher_core::Notation::Engineering,
                separators: true,
            }
        );
    }

    #[test]
    fn an_unknown_notation_reads_as_auto() {
        let store = DocStore::new(MemoryStore::default());
        save_format(&store, "roman").unwrap();
        assert_eq!(
            load_display_prefs(&store).notation,
            epher_core::Notation::Auto
        );
    }

    // A setting that cannot be read reads as unsaved, that setting
    // alone (the TUI's rule for every preference): a malformed
    // format.json costs the notation, never the other two settings, and
    // the door never fails, so the desktop shell's init cannot fail on
    // it (ADR-0010 amendment, 2026-11-28).
    #[cfg(feature = "fs")]
    #[test]
    fn an_unreadable_display_setting_reads_as_unsaved() {
        let dir = tempfile::tempdir().unwrap();
        let store = DocStore::new(epher_store::FsStore::new(dir.path()));
        save_exact(&store, false).unwrap();
        save_separators(&store, true).unwrap();
        std::fs::write(dir.path().join("setting/format.json"), "{not json").unwrap();
        let prefs = load_display_prefs(&store);
        assert!(!prefs.exact_fractions, "a readable setting still applies");
        assert_eq!(prefs.notation, epher_core::Notation::Auto);
        assert!(prefs.separators, "a readable setting still applies");
    }
}

#[test]
fn replay_lines_lists_functions_then_scripts_in_load_order() {
    let store = DocStore::new(MemoryStore::default());
    epher_store::persist::save_script(&store, "later", "x = 2").unwrap();
    epher_store::persist::save_function(&store, "first", "def first() = 1").unwrap();
    let lines = epher_store::persist::replay_lines(&store).unwrap();
    assert_eq!(
        lines,
        vec!["def first() = 1".to_string(), "x = 2".to_string()]
    );
}
