mod cross_module;
mod formatting;

use crate::logic::date_format::{
    DateFieldOrder, detect_date_order_from_languages, normalize_date_format,
};

// describe("日期格式偏好")
// web test: "偏好值规范化"
#[test]
fn normalizes_date_format_preferences() {
    assert_eq!(
        normalize_date_format(Some("YMD")),
        Some(DateFieldOrder::Ymd)
    );
    assert_eq!(
        normalize_date_format(Some("MDY")),
        Some(DateFieldOrder::Mdy)
    );
    assert_eq!(
        normalize_date_format(Some("DMY")),
        Some(DateFieldOrder::Dmy)
    );
    assert_eq!(normalize_date_format(Some("auto")), None);
    assert_eq!(normalize_date_format(Some("zh-CN")), None);
    assert_eq!(normalize_date_format(Some("en-US")), None);
    assert_eq!(normalize_date_format(Some("fr-FR")), None);
    assert_eq!(normalize_date_format(None), None);
}

// web test: "首次打开按首选语言选择日期字段顺序"
#[test]
fn detects_date_order_from_browser_languages() {
    let detect = |languages: &[&str]| detect_date_order_from_languages(languages);
    assert_eq!(detect(&["zh-CN"]), DateFieldOrder::Ymd);
    assert_eq!(detect(&["zh-TW"]), DateFieldOrder::Ymd);
    assert_eq!(detect(&["zh-Hans-SG"]), DateFieldOrder::Ymd);
    assert_eq!(detect(&["ja-JP"]), DateFieldOrder::Ymd);
    assert_eq!(detect(&["en-US"]), DateFieldOrder::Mdy);
    assert_eq!(detect(&["en"]), DateFieldOrder::Mdy);
    assert_eq!(detect(&["en-CA"]), DateFieldOrder::Ymd);
    assert_eq!(detect(&["en-GB"]), DateFieldOrder::Dmy);
    assert_eq!(detect(&["en-AU"]), DateFieldOrder::Dmy);
    assert_eq!(detect(&["en_NZ"]), DateFieldOrder::Dmy);
    assert_eq!(detect(&["fr-FR"]), DateFieldOrder::Dmy);
    assert_eq!(detect(&[]), DateFieldOrder::Mdy);
}
