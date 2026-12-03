//! The shell kernel through the facade: the same classify, prepare and
//! finished-message policy the CLI, TUI and web use (ADR-0010, ADR-0101).

use epher_mobile::{
    classify, message, Localizer, MobileError, PreparedCommand, Session, ShellCommand,
};

#[test]
fn classify_names_the_same_commands_as_the_kernel() {
    assert_eq!(
        classify("save f".to_string()),
        Some(ShellCommand::Save {
            name: "f".to_string()
        })
    );
    assert_eq!(
        classify("save script run".to_string()),
        Some(ShellCommand::SaveScript {
            name: "run".to_string()
        })
    );
    assert_eq!(
        classify("theme night".to_string()),
        Some(ShellCommand::Theme {
            name: "night".to_string()
        })
    );
    assert_eq!(classify("reset".to_string()), Some(ShellCommand::Reset));
    assert_eq!(classify("2 + 2".to_string()), None);
}

#[test]
fn prepare_resolves_a_saved_definition_and_refuses_an_unknown_one() {
    let session = Session::new().expect("the worker thread starts");
    session
        .submit("def f(x) = x ^ 2".to_string())
        .expect("the definition evaluates");
    let localizer = Localizer::resolve(Some("en".to_string()), Vec::new());
    let prepared = session
        .prepare(
            ShellCommand::Save {
                name: "f".to_string(),
            },
            localizer.clone(),
        )
        .expect("f is defined");
    assert_eq!(
        prepared,
        PreparedCommand::SaveFunction {
            name: "f".to_string(),
            source: "def f(x) = x ^ 2".to_string(),
        }
    );

    match session.prepare(
        ShellCommand::Save {
            name: "missing".to_string(),
        },
        localizer,
    ) {
        Err(MobileError::Rejected { message }) => {
            assert!(message.contains("missing"), "{message}");
            assert!(message.contains("no definition"), "{message}");
        }
        other => panic!("an unknown name must be refused, got {other:?}"),
    }
}

#[test]
fn locale_resolution_follows_the_preference_then_the_detected_list() {
    let preferred = Localizer::resolve(Some("de".to_string()), vec!["fr-FR".to_string()]);
    assert_eq!(preferred.locale(), "de");
    let detected = Localizer::resolve(None, vec!["fr-CA".to_string()]);
    assert_eq!(detected.locale(), "fr");
    let unsupported = Localizer::resolve(Some("xx".to_string()), vec!["de-AT".to_string()]);
    assert_eq!(unsupported.locale(), "de");
}

#[test]
fn feedback_arrives_as_a_finished_localized_string() {
    let prepared = PreparedCommand::SaveFunction {
        name: "f".to_string(),
        source: "def f(x) = x ^ 2".to_string(),
    };
    // Fluent isolates the interpolated name: U+2068 ... U+2069. The apps
    // keep them (their text stacks run the bidi algorithm); the terminals
    // strip them. Expected text comes from the catalogs, not the code.
    let english = Localizer::resolve(Some("en".to_string()), Vec::new());
    assert_eq!(
        message(prepared.clone(), english),
        "saved \u{2068}f\u{2069}"
    );
    let german = Localizer::resolve(Some("de".to_string()), Vec::new());
    assert_eq!(message(prepared, german), "\u{2068}f\u{2069} gespeichert");
}

#[test]
fn a_theme_message_is_the_same_sentence_the_tui_shows() {
    let localizer = Localizer::resolve(Some("en".to_string()), Vec::new());
    let prepared = PreparedCommand::Theme {
        name: "night".to_string(),
    };
    assert_eq!(message(prepared, localizer), "Theme: \u{2068}Night\u{2069}");
}
