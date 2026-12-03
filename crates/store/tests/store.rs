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
        let store = DocStore::new(FsStore::open(dir.path()));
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
        let store = DocStore::new(FsStore::open(dir.path()));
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
        let store = DocStore::new(epher_store::FsStore::open(dir.path()));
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

/// The schema door (ADR-0102): every native frontend opens a Store here,
/// never through a raw constructor, so the marker is read before any put.
#[cfg(feature = "fs")]
mod schema_tests {
    use super::*;
    use epher_store::FsStore;

    // An unmarked Store is schema 1 and is adopted in place: no marker is
    // written (a schema-1 binary writes none), and the user's files are
    // byte-identical after the open. This is the released layout every
    // installed Store is in today.
    #[test]
    fn an_unmarked_store_is_schema_1_and_is_adopted_untouched() {
        let dir = tempfile::tempdir().unwrap();
        let store = DocStore::new(FsStore::open(dir.path()));
        store
            .put_function(&FunctionDoc {
                name: "f".into(),
                source: "def f(x) = x ^ 2".into(),
            })
            .unwrap();
        store
            .set_setting("language", serde_json::json!("fr"))
            .unwrap();
        let function_file = dir.path().join("function/f.json");
        let language_file = dir.path().join("setting/language.json");
        let before = (
            std::fs::read(&function_file).unwrap(),
            std::fs::read(&language_file).unwrap(),
        );

        let reopened = FsStore::open(dir.path());
        assert_eq!(reopened.schema_version(), Some(1));
        assert!(!reopened.is_read_only(), "schema 1 is this build's schema");
        assert!(
            !dir.path().join("version.json").exists(),
            "a schema-1 binary writes no marker"
        );
        assert_eq!(
            (
                std::fs::read(&function_file).unwrap(),
                std::fs::read(&language_file).unwrap()
            ),
            before,
            "adoption must not rewrite user data"
        );
        let doc = DocStore::new(reopened).get_function("f").unwrap().unwrap();
        assert_eq!(doc.source, "def f(x) = x ^ 2");
    }

    // A Store already at the binary's schema opens writable, and the open
    // neither rewrites the marker nor the data: an equal number is a no-op.
    #[test]
    fn a_store_at_the_binary_s_schema_opens_writable() {
        let dir = tempfile::tempdir().unwrap();
        std::fs::write(dir.path().join("version.json"), "1").unwrap();
        let store = FsStore::open(dir.path());
        assert_eq!(store.schema_version(), Some(1));
        assert!(!store.is_read_only());
        DocStore::new(store)
            .set_setting("theme", serde_json::json!("dark"))
            .unwrap();
        assert_eq!(
            std::fs::read_to_string(dir.path().join("version.json")).unwrap(),
            "1",
            "the marker is not rewritten when it already matches"
        );
    }

    // A Store written by a newer build opens read-only (ADR-0102,
    // extending ADR-0010's 2026-11-27 unreadable-store rule): its data
    // stays readable, so the user can still see and export it, every
    // write is refused with the distinct error, and the frontend has one
    // warning to print. Nothing on disk changes.
    #[test]
    fn a_newer_store_opens_read_only_and_refuses_writes() {
        let dir = tempfile::tempdir().unwrap();
        std::fs::create_dir_all(dir.path().join("function")).unwrap();
        std::fs::write(
            dir.path().join("function/f.json"),
            r#"{"kind":"function","name":"f","source":"def f(x) = x ^ 2"}"#,
        )
        .unwrap();
        std::fs::write(dir.path().join("version.json"), "2").unwrap();
        let store = DocStore::new(FsStore::open(dir.path()));

        assert_eq!(store.storage().schema_version(), Some(2));
        assert!(store.storage().is_read_only());
        assert_eq!(
            store.storage().read_only(),
            Some(epher_store::ReadOnly::Newer {
                store: 2,
                supported: epher_store::SCHEMA_VERSION,
            })
        );

        // reads succeed
        assert_eq!(
            store.get_function("f").unwrap().unwrap().source,
            "def f(x) = x ^ 2"
        );
        assert_eq!(store.list_functions().unwrap().len(), 1);

        // The reason is typed and carries both numbers; the warning a
        // user reads is composed by the frontend, not here (ADR-0008).
        // writes are refused with the distinct error, and nothing lands
        let err = store
            .put_function(&FunctionDoc {
                name: "g".into(),
                source: "def g(x) = x".into(),
            })
            .unwrap_err();
        match err {
            epher_store::StoreError::ReadOnly(epher_store::ReadOnly::Newer {
                store: 2,
                supported: 1,
            }) => {}
            other => panic!("expected a read-only refusal, got {other:?}"),
        }
        assert!(
            !dir.path().join("function/g.json").exists(),
            "a refused write must not touch the disk"
        );
        // removal is a write too
        assert!(store.storage().remove("function/f").is_err());
        assert!(dir.path().join("function/f.json").exists());
    }

    // A marker lower than the build's schema is brought forward and the
    // marker written once, after which the Store is writable. Schema 0
    // predates the first schema number; with no step defined between 0
    // and 1 the data is untouched, which is exactly what the runner must
    // do for a Store whose layout already matches.
    #[test]
    fn a_lower_marker_migrates_forward_and_writes_the_marker() {
        let dir = tempfile::tempdir().unwrap();
        std::fs::create_dir_all(dir.path().join("setting")).unwrap();
        std::fs::write(
            dir.path().join("setting/theme.json"),
            r#"{"kind":"setting","key":"theme","value":"dark"}"#,
        )
        .unwrap();
        std::fs::write(dir.path().join("version.json"), "0").unwrap();

        let store = DocStore::new(FsStore::open(dir.path()));
        assert_eq!(store.storage().schema_version(), Some(1));
        assert!(!store.storage().is_read_only());
        assert_eq!(
            std::fs::read(dir.path().join("version.json")).unwrap(),
            b"1",
            "the marker is rewritten once, to the build's schema"
        );
        assert_eq!(
            store.get_setting("theme").unwrap(),
            Some(serde_json::json!("dark")),
            "a step with no work leaves the user's data alone"
        );
        // writable after the migration
        store
            .set_setting("language", serde_json::json!("fr"))
            .unwrap();
    }

    // A marker this build cannot parse cannot establish the schema, so the
    // Store is treated like a newer one: readable, never written over.
    #[test]
    fn an_unreadable_marker_opens_read_only() {
        let dir = tempfile::tempdir().unwrap();
        std::fs::write(dir.path().join("version.json"), "{not a number").unwrap();
        let store = DocStore::new(FsStore::open(dir.path()));
        assert_eq!(store.storage().schema_version(), None);
        assert!(store.storage().is_read_only());
        assert_eq!(
            store.storage().read_only(),
            Some(epher_store::ReadOnly::Unknown)
        );
        assert!(store
            .set_setting("theme", serde_json::json!("dark"))
            .is_err());
        assert!(!dir.path().join("setting/theme.json").exists());
    }

    // ADR-0102 with ADR-0008: a Store that opens read-only reports why as the
    // typed reason, both schema numbers included, and composes no sentence.
    // Formatting that sentence belongs to the frontend's Localizer, so this
    // crate exposes no warning string to assert on: the absence is the
    // contract, and the typed reason is what every frontend formats.
    #[test]
    fn a_read_only_store_yields_the_typed_reason_and_no_prose() {
        use epher_store::{ReadOnly, SCHEMA_VERSION};

        let newer = tempfile::tempdir().unwrap();
        std::fs::write(newer.path().join("version.json"), "7").unwrap();
        let store = FsStore::open(newer.path());
        assert_eq!(
            store.read_only(),
            Some(ReadOnly::Newer {
                store: 7,
                supported: SCHEMA_VERSION,
            })
        );

        let unreadable = tempfile::tempdir().unwrap();
        std::fs::write(unreadable.path().join("version.json"), "not a number").unwrap();
        let store = FsStore::open(unreadable.path());
        assert_eq!(store.read_only(), Some(ReadOnly::Unknown));
    }
}
