//! Pure tests for the web boot locale (issue #322, ADR-0008: the browser's
//! own report is the web detection layer, negotiation lives in the i18n
//! crate). Native, no browser needed; the JS read itself stays in the
//! component, two lines.

use epher_web::boot_localizer;

fn detected(codes: &[&str]) -> Vec<String> {
    codes.iter().map(|c| c.to_string()).collect()
}

#[test]
fn the_browser_s_ranked_languages_boot_when_nothing_is_stored() {
    // The acceptance case: zh-CN reported first must win over a later en.
    let l = boot_localizer(None, &detected(&["zh-CN", "en"]));
    assert_eq!(l.locale(), "zh-CN");
}

#[test]
fn unsupported_browser_languages_boot_english_as_before() {
    let l = boot_localizer(None, &detected(&["sv-SE", "ja"]));
    assert_eq!(l.locale(), "en");
}

#[test]
fn a_stored_choice_beats_the_browser_s_report() {
    let l = boot_localizer(Some("de"), &detected(&["zh-CN"]));
    assert_eq!(l.locale(), "de");
}

#[test]
fn an_undetectable_browser_boots_english_as_before() {
    // Outside a browser (native test runs) the report is empty: the
    // pre-#322 behaviour must be unchanged.
    let l = boot_localizer(None, &[]);
    assert_eq!(l.locale(), "en");
}

#[test]
fn a_stored_choice_the_app_no_longer_ships_is_ignored() {
    // Old localStorage from a retired locale must not strand the app
    // off-catalog: resolution falls through to detection.
    let l = boot_localizer(Some("tlh"), &detected(&["fr-FR"]));
    assert_eq!(l.locale(), "fr");
}
