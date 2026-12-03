//! The generator's public behaviour: Fluent in, platform catalogs out.

use epher_native_catalogs::{
    android_qualifier, apple_locale, load_sources, native_catalog_key, parse_ftl, read_catalogs,
    render, workspace_root, write_from,
};
use std::collections::BTreeMap;
use std::fs;
use std::path::PathBuf;

fn temp_root(name: &str) -> PathBuf {
    let path = std::env::temp_dir().join(format!(
        "epher-native-catalogs-{}-{name}",
        std::process::id()
    ));
    let _ = fs::remove_dir_all(&path);
    fs::create_dir_all(&path).unwrap();
    path
}

fn sources(entries: &[(&str, &str)]) -> BTreeMap<String, Vec<epher_native_catalogs::Message>> {
    entries
        .iter()
        .map(|(locale, source)| (locale.to_string(), parse_ftl(source).unwrap()))
        .collect()
}

fn ios_value(rendered: &epher_native_catalogs::Rendered, key: &str, locale: &str) -> String {
    // The Apple catalog is keyed by the shared native catalog key, not by the
    // Fluent id.
    let key = native_catalog_key(key);
    let json: serde_json::Value = serde_json::from_str(&rendered.ios).unwrap();
    json["strings"][key.as_str()]["localizations"][locale]["stringUnit"]["value"]
        .as_str()
        .unwrap_or_else(|| panic!("missing {locale} value for {key}"))
        .to_string()
}

fn android_value(
    rendered: &epher_native_catalogs::Rendered,
    qualifier: &str,
    name: &str,
) -> String {
    let xml = rendered
        .android
        .get(qualifier)
        .unwrap_or_else(|| panic!("missing {qualifier} catalog"));
    let needle = format!("<string name=\"{name}\"");
    xml.lines()
        .find(|line| line.contains(&needle))
        .unwrap_or_else(|| panic!("missing {name} in {qualifier}"))
        .trim()
        .to_string()
}

#[test]
fn placeholders_become_positional_format_specifiers() {
    let rendered = render(&sources(&[("en", "saved = saved { $name }\n")])).unwrap();
    assert_eq!(ios_value(&rendered, "saved", "en"), "saved %1$@");
    assert_eq!(
        android_value(&rendered, "values", "saved"),
        "<string name=\"saved\">saved %1$s</string>"
    );
}

#[test]
fn reordered_placeholders_keep_the_english_argument_positions() {
    let rendered = render(&sources(&[
        ("en", "pair = { $x } then { $y }\n"),
        ("fr", "pair = { $y } puis { $x }\n"),
    ]))
    .unwrap();
    assert_eq!(ios_value(&rendered, "pair", "en"), "%1$@ then %2$@");
    assert_eq!(ios_value(&rendered, "pair", "fr"), "%2$@ puis %1$@");
    assert_eq!(
        android_value(&rendered, "values-fr", "pair"),
        "<string name=\"pair\">%2$s puis %1$s</string>"
    );
}

#[test]
fn rejects_plural_selects_instead_of_dropping_variants() {
    let error = parse_ftl("items = { $n ->\n    [one] one\n   *[other] many\n}\n").unwrap_err();
    assert!(
        error.to_string().contains("select"),
        "unexpected error: {error}"
    );
}

#[test]
fn rejects_message_attributes() {
    let error = parse_ftl("hello = Hello\n    .tooltip = A tooltip\n").unwrap_err();
    assert!(
        error.to_string().contains("attribute"),
        "unexpected error: {error}"
    );
}

#[test]
fn native_keys_are_lowercase_and_tag_the_uppercase_letters() {
    assert_eq!(native_catalog_key("app-name"), "app_name");
    assert_eq!(native_catalog_key("key-hint-g"), "key_hint_g");
    assert_eq!(native_catalog_key("key-hint-G"), "key_hint_g_upper_g");
    assert_eq!(native_catalog_key("key-hint-m_p"), "key_hint_m_p");
    assert_eq!(native_catalog_key("key-hint-m_P"), "key_hint_m_p_upper_p");
    assert_eq!(native_catalog_key("key-hint-ABc"), "key_hint_abc_upper_ab");
}

#[test]
fn two_fluent_keys_that_map_to_one_native_key_fail_loudly() {
    let error = render(&sources(&[("en", "a-b = one\na_b = two\n")])).unwrap_err();
    assert!(
        error.to_string().contains("a_b"),
        "unexpected error: {error}"
    );
}

#[test]
fn android_escaping_follows_the_resource_rules() {
    let rendered = render(&sources(&[(
        "en",
        "quote = Couldn't copy the \"SVG\"\nchars = a & b < c > d\nleading = @string/foo\npercent = 5% is 0.05\npercent-arg = { $n }% done\n",
    )]))
    .unwrap();

    assert_eq!(
        android_value(&rendered, "values", "quote"),
        "<string name=\"quote\">Couldn\\'t copy the \\\"SVG\\\"</string>"
    );
    assert_eq!(
        android_value(&rendered, "values", "chars"),
        "<string name=\"chars\">a &amp; b &lt; c &gt; d</string>"
    );
    assert_eq!(
        android_value(&rendered, "values", "leading"),
        "<string name=\"leading\">\\@string/foo</string>"
    );
    assert_eq!(
        android_value(&rendered, "values", "percent"),
        "<string name=\"percent\" formatted=\"false\">5% is 0.05</string>"
    );
    assert_eq!(
        android_value(&rendered, "values", "percent_arg"),
        "<string name=\"percent_arg\">%1$s%% done</string>"
    );
}

#[test]
fn apple_values_are_plain_text_with_doubled_percent_only_when_formatted() {
    let rendered = render(&sources(&[(
        "en",
        "quote = Couldn't copy the \"SVG\"\nchars = a & b < c > d\npercent = 5% is 0.05\npercent-arg = { $n }% done\n",
    )]))
    .unwrap();

    assert_eq!(
        ios_value(&rendered, "quote", "en"),
        "Couldn't copy the \"SVG\""
    );
    assert_eq!(ios_value(&rendered, "chars", "en"), "a & b < c > d");
    assert_eq!(ios_value(&rendered, "percent", "en"), "5% is 0.05");
    assert_eq!(ios_value(&rendered, "percent-arg", "en"), "%1$@%% done");
}

#[test]
fn fluent_comments_travel_to_the_apple_catalog() {
    let rendered = render(&sources(&[("en", "# translator note\napp-name = epher\n")])).unwrap();
    let json: serde_json::Value = serde_json::from_str(&rendered.ios).unwrap();
    assert_eq!(
        json["strings"][native_catalog_key("app-name").as_str()]["comment"],
        "translator note"
    );
}

#[test]
fn locales_map_to_platform_identifiers() {
    assert_eq!(apple_locale("zh-CN"), "zh-Hans");
    assert_eq!(apple_locale("en"), "en");
    assert_eq!(android_qualifier("en"), "values");
    assert_eq!(android_qualifier("zh-CN"), "values-b+zh+Hans");
    assert_eq!(android_qualifier("ar"), "values-ar");
}

#[test]
fn write_then_read_round_trips_and_prunes_stale_generated_dirs() {
    let root = temp_root("round-trip");
    let source_root = root.join("source");
    let out_root = root.join("out");
    fs::create_dir_all(source_root.join("crates/i18n/locales")).unwrap();
    fs::write(
        source_root.join("crates/i18n/locales/en.ftl"),
        "app-name = epher\nsaved = saved { $name }\n",
    )
    .unwrap();
    fs::write(
        source_root.join("crates/i18n/locales/fr.ftl"),
        "app-name = epher\nsaved = enregistré { $name }\n",
    )
    .unwrap();

    // A stale locale directory carrying the generator's marker is removed;
    // one without it is left alone.
    let stale = out_root.join("apps/android/app/src/main/res/values-it");
    fs::create_dir_all(&stale).unwrap();
    fs::write(
        stale.join("strings.xml"),
        "<?xml version=\"1.0\" encoding=\"utf-8\"?>\n<!-- Generated by epher-native-catalogs; do not edit. -->\n<resources/>\n",
    )
    .unwrap();
    let hand_kept = out_root.join("apps/android/app/src/main/res/values-night");
    fs::create_dir_all(&hand_kept).unwrap();
    fs::write(hand_kept.join("strings.xml"), "<resources/>\n").unwrap();

    write_from(&source_root, &out_root).unwrap();

    assert!(out_root
        .join("apps/ios/Epher/Resources/Localizable.xcstrings")
        .is_file());
    assert!(out_root
        .join("apps/android/app/src/main/res/values/strings.xml")
        .is_file());
    assert!(out_root
        .join("apps/android/app/src/main/res/values-fr/strings.xml")
        .is_file());
    assert!(!stale.exists(), "a stale generated directory survived");
    assert!(hand_kept.exists(), "an unrelated directory was removed");

    let catalogs = read_catalogs(&out_root, &["en".to_string(), "fr".to_string()]).unwrap();
    assert_eq!(
        catalogs.ios.keys().cloned().collect::<Vec<_>>(),
        vec!["app_name".to_string(), "saved".to_string()]
    );
    assert_eq!(
        catalogs.android["fr"].keys().cloned().collect::<Vec<_>>(),
        vec!["app_name".to_string(), "saved".to_string()]
    );
    assert_eq!(catalogs.ios["saved"]["fr"], "enregistré %1$@");
}

#[test]
fn rendering_the_real_catalogs_covers_every_locale() {
    let root = workspace_root();
    let sources = load_sources(&root).unwrap();
    assert_eq!(sources.len(), 8, "the eight .ftl files went missing");
    let rendered = render(&sources).unwrap();

    let en_keys: Vec<&String> = sources["en"].iter().map(|m| &m.key).collect();
    assert!(en_keys.len() >= 380, "the catalog lost keys");
    let hints = en_keys
        .iter()
        .filter(|key| key.starts_with("key-hint-"))
        .count();
    assert!(hints >= 130, "the hint catalog went missing");
    assert_eq!(rendered.android.len(), 8);
    for (locale, messages) in &sources {
        assert_eq!(
            messages.len(),
            en_keys.len(),
            "{locale} does not carry the English key set"
        );
    }
}

#[test]
fn rendering_is_deterministic() {
    let root = workspace_root();
    let sources = load_sources(&root).unwrap();
    let first = render(&sources).unwrap();
    let second = render(&sources).unwrap();
    assert_eq!(first.ios, second.ios);
    assert_eq!(first.android, second.android);
}
