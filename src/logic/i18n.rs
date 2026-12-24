//! Locale identification and language detection (from `i18n.ts`).

use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum Locale {
    #[default]
    Zh,
    En,
}

impl Locale {
    pub const ALL: [Locale; 2] = [Locale::Zh, Locale::En];

    pub const fn as_str(self) -> &'static str {
        match self {
            Locale::Zh => "zh",
            Locale::En => "en",
        }
    }
}

pub const DEFAULT_LOCALE: Locale = Locale::Zh;
pub const LOCALES: [Locale; 2] = [Locale::Zh, Locale::En];

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct LocaleOption {
    pub value: Locale,
    pub label: &'static str,
    pub short_label: &'static str,
}

pub const LOCALE_OPTIONS: [LocaleOption; 2] = [
    LocaleOption {
        value: Locale::Zh,
        label: "简体中文",
        short_label: "中",
    },
    LocaleOption {
        value: Locale::En,
        label: "English",
        short_label: "EN",
    },
];

/// Exact match: `"zh"` / `"en"` only (`"EN"` is invalid).
pub fn normalize_locale(value: Option<&str>) -> Option<Locale> {
    match value {
        Some("zh") => Some(Locale::Zh),
        Some("en") => Some(Locale::En),
        _ => None,
    }
}

/// First non-empty preferred language, lowercased with `_` normalized to `-`.
pub(crate) fn primary_language<S: AsRef<str>>(languages: &[S]) -> Option<String> {
    languages
        .iter()
        .map(|language| language.as_ref().trim())
        .find(|language| !language.is_empty())
        .map(|language| language.to_lowercase().replace('_', "-"))
}

pub(crate) fn split_language_region(normalized: &str) -> (&str, Vec<&str>) {
    let mut parts = normalized.split('-');
    let language = parts.next().unwrap_or("");
    let regions = parts.filter(|part| !part.is_empty()).collect();
    (language, regions)
}

/// Simplified Chinese includes `zh`, `zh-CN`, `zh-SG`, `zh-MY`, `zh-Hans*`;
/// Traditional (`zh-TW`, `zh-HK`, `zh-MO`, `zh-Hant*`) is excluded.
pub fn is_simplified_chinese_locale(language_tag: &str) -> bool {
    let normalized = language_tag.trim().to_lowercase().replace('_', "-");
    if normalized.is_empty() {
        return false;
    }
    let parts: Vec<&str> = normalized.split('-').collect();
    if parts.first() != Some(&"zh") {
        return false;
    }
    if parts.contains(&"hant") {
        return false;
    }
    !parts.iter().any(|part| matches!(*part, "tw" | "hk" | "mo"))
}

/// Simplified Chinese → `Zh`, every other language (including Traditional) → `En`.
pub fn detect_locale_from_languages<S: AsRef<str>>(languages: &[S]) -> Locale {
    match primary_language(languages) {
        Some(primary) if is_simplified_chinese_locale(&primary) => Locale::Zh,
        _ => Locale::En,
    }
}

/// Prefer a saved locale; fall back to language detection.
pub fn resolve_initial_locale<S: AsRef<str>>(
    stored_locale: Option<&str>,
    languages: &[S],
) -> Locale {
    normalize_locale(stored_locale).unwrap_or_else(|| detect_locale_from_languages(languages))
}

/// System language tag from `sys-locale` (runtime adapter; pure logic takes slices).
pub fn system_language() -> Option<String> {
    sys_locale::get_locale()
}
