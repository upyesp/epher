//! The Store's document surface through the facade (ADR-0002, ADR-0102):
//! history, the shared binding snapshot, saved definitions, and settings.
//!
//! These run over the in-memory backend until #308 splits `FsStore` from
//! the `notify` watcher; the schema and the calls are the ones the
//! filesystem backend will serve.

use epher_mobile::{DisplayPreferences, Localizer, ResultNotation, Session, ShellCommand, Store};

#[test]
fn history_round_trips_between_a_session_and_the_store() {
    let session = Session::new().expect("the worker thread starts");
    session.submit("2 + 5".to_string()).unwrap();
    session.submit("sqrt(81)".to_string()).unwrap();
    let store = Store::open_in_memory();
    store.save_history(session.history().unwrap()).unwrap();

    let restarted = Session::new().expect("the worker thread starts");
    restarted.restore_history(store.history().unwrap()).unwrap();
    assert_eq!(restarted.history().unwrap(), session.history().unwrap());
    assert_eq!(restarted.history().unwrap()[1].out.as_deref(), Some("= 9"));
}

#[test]
fn a_saved_function_runs_again_after_replay() {
    let store = Store::open_in_memory();
    let session = Session::new().expect("the worker thread starts");
    session.submit("def square(x) = x ^ 2".to_string()).unwrap();
    let localizer = Localizer::resolve(Some("en".to_string()), Vec::new());
    let handled = session
        .run_command(
            ShellCommand::Save {
                name: "square".to_string(),
            },
            store.clone(),
            localizer,
        )
        .unwrap();
    assert!(!handled.error, "{:?}", handled.message);

    // The startup recipe: replay every saved line into a fresh session.
    let restarted = Session::new().expect("the worker thread starts");
    for line in store.replay_lines().unwrap() {
        restarted.submit_quiet(line).unwrap();
    }
    assert_eq!(restarted.submit("square(7)".to_string()).unwrap(), "= 49");
}

#[test]
fn the_binding_snapshot_restores_ans_and_assignments() {
    let session = Session::new().expect("the worker thread starts");
    session.submit("offset = 40".to_string()).unwrap();
    session.submit("offset + 2".to_string()).unwrap();
    let store = Store::open_in_memory();
    store.save_bindings(session.bindings().unwrap()).unwrap();

    let restarted = Session::new().expect("the worker thread starts");
    restarted
        .restore_bindings(store.bindings().unwrap().expect("a saved snapshot"))
        .unwrap();
    assert_eq!(
        restarted.submit("ans + offset".to_string()).unwrap(),
        "= 82"
    );
}

#[test]
fn settings_round_trip_through_the_store() {
    let store = Store::open_in_memory();
    assert_eq!(store.language().unwrap(), None);
    assert_eq!(store.theme().unwrap(), None);
    // The defaults every frontend resolves from an unset store (ADR-0043).
    assert_eq!(
        store.display_preferences(),
        DisplayPreferences {
            exact_fractions: true,
            notation: ResultNotation::Auto,
            separators: false,
        }
    );

    store.save_language("de".to_string()).unwrap();
    store.save_theme("night".to_string()).unwrap();
    store
        .save_display_preferences(DisplayPreferences {
            exact_fractions: false,
            notation: ResultNotation::Engineering,
            separators: true,
        })
        .unwrap();
    assert_eq!(store.language().unwrap().as_deref(), Some("de"));
    assert_eq!(store.theme().unwrap().as_deref(), Some("night"));
    assert_eq!(
        store.display_preferences(),
        DisplayPreferences {
            exact_fractions: false,
            notation: ResultNotation::Engineering,
            separators: true,
        }
    );
}

#[test]
fn a_theme_command_persists_the_setting_and_answers_in_the_locale() {
    let store = Store::open_in_memory();
    let session = Session::new().expect("the worker thread starts");
    let localizer = Localizer::resolve(Some("de".to_string()), Vec::new());
    let handled = session
        .run_command(
            ShellCommand::Theme {
                name: "night".to_string(),
            },
            store.clone(),
            localizer,
        )
        .unwrap();
    assert!(!handled.error);
    assert_eq!(handled.theme.as_deref(), Some("night"));
    assert!(handled.message.contains("Nacht"), "{}", handled.message);
    assert_eq!(store.theme().unwrap().as_deref(), Some("night"));
}

#[test]
fn a_refused_command_writes_nothing() {
    let store = Store::open_in_memory();
    let session = Session::new().expect("the worker thread starts");
    let localizer = Localizer::resolve(Some("en".to_string()), Vec::new());
    let handled = session
        .run_command(
            ShellCommand::Save {
                name: "missing".to_string(),
            },
            store.clone(),
            localizer,
        )
        .unwrap();
    assert!(handled.error);
    assert!(store.replay_lines().unwrap().is_empty());
}
