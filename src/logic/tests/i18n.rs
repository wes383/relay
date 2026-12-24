mod formatting;
mod seed;

use crate::logic::i18n::{
    Locale, detect_locale_from_languages, is_simplified_chinese_locale, normalize_locale,
    resolve_initial_locale,
};

// describe("语言检测")
// web test: "首选语言为简体中文时使用中文"
#[test]
fn simplified_chinese_primary_language_selects_chinese() {
    for tag in ["zh", "zh-CN", "zh-Hans", "zh-hans-cn", "zh-SG", "zh_CN"] {
        assert!(is_simplified_chinese_locale(tag), "{tag}");
    }
    assert_eq!(
        detect_locale_from_languages(&["zh-CN", "en-US"]),
        Locale::Zh
    );
    assert_eq!(detect_locale_from_languages(&["zh-Hans-SG"]), Locale::Zh);
}

// web test: "繁体和所有其它语言一律使用英文"
#[test]
fn traditional_chinese_and_all_other_languages_use_english() {
    for tag in [
        "zh-TW",
        "zh-HK",
        "zh-MO",
        "zh-Hant",
        "zh-Hant-TW",
        "en-US",
        "ja-JP",
    ] {
        assert!(!is_simplified_chinese_locale(tag), "{tag}");
    }
    assert_eq!(
        detect_locale_from_languages(&["zh-TW", "zh-CN"]),
        Locale::En
    );
    assert_eq!(detect_locale_from_languages(&["zh-HK"]), Locale::En);
    assert_eq!(
        detect_locale_from_languages(&["en-US", "zh-CN"]),
        Locale::En
    );
    assert_eq!(detect_locale_from_languages(&["ja-JP"]), Locale::En);
    assert_eq!(detect_locale_from_languages::<&str>(&[]), Locale::En);
    assert_eq!(detect_locale_from_languages(&["", "zh-CN"]), Locale::Zh);
}

// web test: "resolveInitialLocale 优先使用已保存的语言"
#[test]
fn resolve_initial_locale_prefers_saved_language() {
    assert_eq!(resolve_initial_locale(Some("zh"), &["en-US"]), Locale::Zh);
    assert_eq!(resolve_initial_locale(Some("en"), &["zh-CN"]), Locale::En);
    assert_eq!(resolve_initial_locale(None, &["zh-CN"]), Locale::Zh);
    assert_eq!(resolve_initial_locale(Some("fr"), &["en-GB"]), Locale::En);
    assert_eq!(normalize_locale(Some("zh")), Some(Locale::Zh));
    assert_eq!(normalize_locale(Some("EN")), None);
    assert_eq!(normalize_locale(None), None);
}
