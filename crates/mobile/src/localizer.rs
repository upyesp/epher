//! The localized feedback resolver (ADR-0008, ADR-0101).
//!
//! The apps resolve their static chrome through the platform's own string
//! catalogs, but feedback the Rust side composes (`saved`, `theme-set`,
//! `reset-ok` and the rest of `epher_shell::message`) keeps being composed
//! in Rust. That needs the same Fluent catalogs the other frontends carry,
//! so this object carries the locale choice across the FFI; the apps never
//! load Fluent themselves.
//!
//! # Why this object is a choice, not a loaded bundle
//!
//! `epher_i18n::Localizer` is neither `Send` nor `Sync`: Fluent's bundle
//! memoises formatting in a `RefCell` (`intl-memoizer`'s
//! `IntlLangMemoizer`), and UniFFI requires every exported object to be
//! `Send + Sync`. A loaded bundle therefore cannot live in the handle. The
//! facade keeps the resolved inputs (the stored preference and the
//! detected locale list) and builds a bundle on whichever thread composes
//! a message, dropping it before returning. The bundle is short lived by
//! construction and costs two catalog parses; messages are user actions
//! (`save`, `theme`, `language`), not per-keystroke work, so a cache would
//! buy little and would need a second confined worker.

use std::sync::Arc;

/// A placeholder argument for [`Localizer::lookup_args`].
#[derive(Debug, Clone, PartialEq, Eq, uniffi::Record)]
pub struct LookupArgument {
    pub name: String,
    pub value: String,
}

/// A resolved locale, with English as the always complete fallback.
#[derive(uniffi::Object)]
pub struct Localizer {
    /// The stored `language` preference, when it named a supported locale.
    preference: Option<String>,
    /// The platform's detected locales; negotiated when no preference wins.
    detected: Vec<String>,
    /// The negotiated locale, one of `SUPPORTED_LOCALES`.
    locale: String,
}

#[uniffi::export]
impl Localizer {
    /// Resolve the locale: the stored `language` preference wins when it is
    /// one of `SUPPORTED_LOCALES`; otherwise the detected list is
    /// negotiated, and English is the fallback. The app passes the
    /// platform's own detected locales (`Locale.preferredLanguages` on
    /// iOS, `LocaleList.getDefault()` on Android), the same list it hands
    /// its native catalogs, so the two resolutions agree (ADR-0101).
    #[uniffi::constructor]
    pub fn resolve(preference: Option<String>, detected: Vec<String>) -> Arc<Self> {
        let locale = epher_i18n::Localizer::resolve(preference.as_deref(), &detected)
            .locale()
            .to_string();
        Arc::new(Self {
            preference,
            detected,
            locale,
        })
    }

    /// The locale in use, one of `en`, `zh-CN`, `hi`, `es`, `fr`, `ar`,
    /// `de`, `pt`.
    pub fn locale(&self) -> String {
        self.locale.clone()
    }

    /// Look a message up, falling back to English and then to the key.
    pub fn lookup(&self, key: String) -> String {
        self.build().lookup(&key)
    }

    /// Look a message up with placeholder arguments.
    pub fn lookup_args(&self, key: String, arguments: Vec<LookupArgument>) -> String {
        let pairs: Vec<(&str, &str)> = arguments
            .iter()
            .map(|a| (a.name.as_str(), a.value.as_str()))
            .collect();
        self.build().lookup_args(&key, &pairs)
    }
}

impl Localizer {
    /// Build a bundle for this locale on the calling thread. The result is
    /// `!Send`, so callers use it where it is built; nothing returns it.
    pub(crate) fn build(&self) -> epher_i18n::Localizer {
        epher_i18n::Localizer::resolve(self.preference.as_deref(), &self.detected)
    }
}
