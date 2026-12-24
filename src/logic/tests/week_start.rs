use crate::logic::i18n::Locale;
use crate::logic::quick_date_options::{QuickDateOption, get_quick_date_options};
use crate::logic::week_start::{
    DEFAULT_WEEK_START, WEEK_START_OPTIONS, WeekStart, detect_week_start_from_languages,
    normalize_week_start,
};

fn option(label: &str, value: &str) -> QuickDateOption {
    QuickDateOption {
        label: label.to_string(),
        value: value.to_string(),
    }
}

// web test: "选项与规范化"
#[test]
fn options_and_normalization() {
    assert_eq!(
        WEEK_START_OPTIONS,
        [WeekStart::Sunday, WeekStart::Monday, WeekStart::Saturday]
    );
    assert_eq!(DEFAULT_WEEK_START, WeekStart::Monday);
    assert_eq!(normalize_week_start(Some("0")), Some(WeekStart::Sunday));
    assert_eq!(normalize_week_start(Some("1")), Some(WeekStart::Monday));
    assert_eq!(normalize_week_start(Some("6")), Some(WeekStart::Saturday));
    assert_eq!(normalize_week_start(Some("2")), None);
    assert_eq!(normalize_week_start(Some("3")), None);
    assert_eq!(normalize_week_start(None), None);
}

// web test: "快捷日期选项跟随一周第一天"
#[test]
fn quick_date_options_follow_week_start() {
    let monday = get_quick_date_options("2026-12-22", Locale::Zh, WeekStart::Monday);
    assert_eq!(
        monday,
        vec![
            option("今天", "2026-12-22"),
            option("明天", "2026-12-23"),
            option("后天", "2026-12-24"),
            option("本周末", "2026-12-27"),
            option("下周一", "2026-12-28"),
        ]
    );

    let sunday = get_quick_date_options("2026-12-22", Locale::Zh, WeekStart::Sunday);
    assert_eq!(
        sunday,
        vec![
            option("今天", "2026-12-22"),
            option("明天", "2026-12-23"),
            option("后天", "2026-12-24"),
            option("本周末", "2026-12-26"),
            option("下周日", "2026-12-27"),
        ]
    );

    let saturday = get_quick_date_options("2026-12-22", Locale::En, WeekStart::Saturday);
    assert_eq!(
        saturday,
        vec![
            option("Today", "2026-12-22"),
            option("Tomorrow", "2026-12-23"),
            option("In 2 days", "2026-12-24"),
            option("Weekend", "2026-12-27"),
            option("Next Sat", "2026-12-26"),
        ]
    );

    let sunday_start_on_saturday =
        get_quick_date_options("2026-12-26", Locale::En, WeekStart::Sunday);
    assert_eq!(sunday_start_on_saturday[3].value, "2026-12-26");
    assert_eq!(sunday_start_on_saturday[4].value, "2026-12-27");
    assert_eq!(sunday_start_on_saturday[4].label, "Next Sun");

    let sunday_start_on_sunday =
        get_quick_date_options("2026-12-27", Locale::Zh, WeekStart::Sunday);
    assert_eq!(sunday_start_on_sunday[3].value, "2027-01-02");
    assert_eq!(sunday_start_on_sunday[4].value, "2027-01-03");
}

// web test: "按浏览器首选语言判断默认值"
#[test]
fn detects_default_from_browser_languages() {
    assert_eq!(
        detect_week_start_from_languages(&["zh-CN"]),
        WeekStart::Monday
    );
    assert_eq!(
        detect_week_start_from_languages(&["zh-TW"]),
        WeekStart::Sunday
    );
    assert_eq!(
        detect_week_start_from_languages(&["en-US"]),
        WeekStart::Sunday
    );
    assert_eq!(detect_week_start_from_languages(&["en"]), WeekStart::Sunday);
    assert_eq!(
        detect_week_start_from_languages(&["en-GB"]),
        WeekStart::Monday
    );
    assert_eq!(
        detect_week_start_from_languages(&["en_CA"]),
        WeekStart::Sunday
    );
    assert_eq!(
        detect_week_start_from_languages(&["fr-FR"]),
        WeekStart::Monday
    );
    assert_eq!(
        detect_week_start_from_languages(&["ja-JP"]),
        WeekStart::Sunday
    );
    let empty: [&str; 0] = [];
    assert_eq!(detect_week_start_from_languages(&empty), WeekStart::Monday);
    assert_eq!(detect_week_start_from_languages(&empty), DEFAULT_WEEK_START);
}
