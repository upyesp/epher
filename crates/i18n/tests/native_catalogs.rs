//! The native string catalogs are derived output (ADR-0101): every key the
//! Fluent catalogs define must map into every locale's Apple and Android
//! catalog, and no catalog may invent a key the `.ftl` sources lack.

use epher_native_catalogs::{
    android_qualifier, apple_locale, native_catalog_key, read_catalogs, workspace_root,
    ANDROID_RES_DIR,
};
use std::collections::BTreeSet;
use std::fs;
use std::path::Path;

fn ftl_keys(locale: &str) -> BTreeSet<String> {
    let path = Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("locales")
        .join(format!("{locale}.ftl"));
    let source =
        fs::read_to_string(&path).unwrap_or_else(|error| panic!("{}: {error}", path.display()));
    let resource = fluent_syntax::parser::parse(source.as_str())
        .unwrap_or_else(|(_, errors)| panic!("{locale}.ftl: {} errors", errors.len()));
    resource
        .body
        .into_iter()
        .filter_map(|entry| match entry {
            fluent_syntax::ast::Entry::Message(message) => Some(message.id.name.to_string()),
            _ => None,
        })
        .collect()
}

fn supported() -> Vec<String> {
    epher_i18n::SUPPORTED_LOCALES
        .iter()
        .map(|locale| (*locale).to_string())
        .collect()
}

/// A dropped translation fails on the Fluent side too, not only once it has
/// reached the native catalogs.
#[test]
fn every_ftl_locale_carries_the_english_key_set() {
    let english = ftl_keys("en");
    assert!(english.len() >= 380, "the English catalog lost keys");
    for locale in epher_i18n::SUPPORTED_LOCALES {
        assert_eq!(
            ftl_keys(locale),
            english,
            "{locale}.ftl does not carry the English key set"
        );
    }
}

#[test]
fn generated_catalogs_carry_every_key_in_every_locale() {
    let root = workspace_root();
    let catalogs = read_catalogs(&root, &supported()).expect("the native catalogs are missing");
    let english = ftl_keys("en");

    let native: BTreeSet<String> = english.iter().map(|key| native_catalog_key(key)).collect();
    assert_eq!(
        native.len(),
        english.len(),
        "two .ftl keys share one native catalog key"
    );
    assert_eq!(
        catalogs.ios.keys().cloned().collect::<BTreeSet<_>>(),
        native,
        "the Apple catalog has a key the .ftl catalogs lack"
    );
    for locale in epher_i18n::SUPPORTED_LOCALES {
        let apple = apple_locale(locale);
        let in_apple: BTreeSet<String> = catalogs
            .ios
            .iter()
            .filter(|(_, translations)| translations.contains_key(&apple))
            .map(|(key, _)| key.clone())
            .collect();
        assert_eq!(in_apple, native, "{locale} lost Apple translations");

        assert_eq!(
            catalogs.android[*locale]
                .keys()
                .cloned()
                .collect::<BTreeSet<_>>(),
            native,
            "{locale} lost Android resources"
        );
    }
}

#[test]
fn generated_catalogs_have_no_extra_locale_and_every_key_has_every_locale() {
    let root = workspace_root();
    let catalogs = read_catalogs(&root, &supported()).expect("the native catalogs are missing");
    let expected_apple: BTreeSet<String> = epher_i18n::SUPPORTED_LOCALES
        .iter()
        .map(|locale| apple_locale(locale))
        .collect();
    for (key, translations) in &catalogs.ios {
        assert_eq!(
            translations.keys().cloned().collect::<BTreeSet<_>>(),
            expected_apple,
            "{key} does not carry every Apple locale"
        );
    }

    let expected_qualifiers: BTreeSet<String> = epher_i18n::SUPPORTED_LOCALES
        .iter()
        .map(|locale| android_qualifier(locale))
        .collect();
    let res = root.join(ANDROID_RES_DIR);
    let mut found = BTreeSet::new();
    for entry in fs::read_dir(&res).unwrap_or_else(|error| panic!("{}: {error}", res.display())) {
        let entry = entry.expect("a readable resource directory");
        if entry.path().is_dir() && entry.path().join("strings.xml").is_file() {
            found.insert(entry.file_name().to_string_lossy().to_string());
        }
    }
    assert_eq!(found, expected_qualifiers, "the Android locale set drifted");
}
