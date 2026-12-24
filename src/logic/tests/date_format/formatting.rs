use super::*;
use crate::logic::date_format::{
    DateMonthStyle, DateWeekdayStyle, DateWithWeekdayOptions, format_date_with_optional_year,
    format_date_with_weekday, format_full_date, format_month_day, format_month_year,
    format_week_range, format_weekday_short, get_weekday_header_labels,
};
use crate::logic::i18n::Locale;
use crate::logic::week_start::WeekStart;
use chrono::NaiveDate;

const SHORT: DateMonthStyle = DateMonthStyle::Short;
const LONG: DateMonthStyle = DateMonthStyle::Long;

// describe("字段顺序与语言独立时的日期输出")
// web test: "只有月日、不带年份"
#[test]
fn month_and_day_without_year() {
    use DateFieldOrder::{Dmy, Mdy, Ymd};

    assert_eq!(
        format_month_day("2026-03-08", Locale::Zh, Ymd, SHORT),
        "3月8日"
    );
    assert_eq!(
        format_month_day("2026-03-08", Locale::Zh, Mdy, SHORT),
        "3月8日"
    );
    assert_eq!(
        format_month_day("2026-03-08", Locale::Zh, Dmy, SHORT),
        "8日 3月"
    );
    assert_eq!(
        format_month_day("2026-03-08", Locale::En, Mdy, SHORT),
        "Mar 8"
    );
    assert_eq!(
        format_month_day("2026-03-08", Locale::En, Mdy, LONG),
        "March 8"
    );
    assert_eq!(
        format_month_day("2026-03-08", Locale::En, Dmy, SHORT),
        "8 Mar"
    );
    assert_eq!(
        format_month_day("2026-03-08", Locale::En, Dmy, LONG),
        "8 March"
    );
    assert_eq!(
        format_month_day("2026-03-08", Locale::En, Ymd, SHORT),
        "Mar 8"
    );
}

// web test: "完整日期区分缩写与完整月份"
#[test]
fn full_date_distinguishes_short_and_long_months() {
    use DateFieldOrder::{Dmy, Mdy, Ymd};

    assert_eq!(
        format_full_date("2026-03-08", Locale::Zh, Ymd, SHORT),
        "2026年3月8日"
    );
    assert_eq!(
        format_full_date("2026-03-08", Locale::Zh, Mdy, SHORT),
        "3月8日, 2026"
    );
    assert_eq!(
        format_full_date("2026-03-08", Locale::Zh, Dmy, SHORT),
        "8日 3月 2026"
    );

    assert_eq!(
        format_full_date("2026-03-08", Locale::En, Mdy, SHORT),
        "Mar 8, 2026"
    );
    assert_eq!(
        format_full_date("2026-03-08", Locale::En, Mdy, LONG),
        "March 8, 2026"
    );
    assert_eq!(
        format_full_date("2026-03-08", Locale::En, Dmy, SHORT),
        "8 Mar 2026"
    );
    assert_eq!(
        format_full_date("2026-03-08", Locale::En, Dmy, LONG),
        "8 March 2026"
    );
    assert_eq!(
        format_full_date("2026-03-08", Locale::En, Ymd, SHORT),
        "2026 Mar 8"
    );
    assert_eq!(
        format_full_date("2026-03-08", Locale::En, Ymd, LONG),
        "2026 March 8"
    );
}

// web test: "按参考年份决定是否显示年份"
#[test]
fn optional_year_depends_on_reference_year() {
    use DateFieldOrder::{Dmy, Mdy, Ymd};

    assert_eq!(
        format_date_with_optional_year("2026-03-08", "2026-12-22", Locale::Zh, Ymd, SHORT),
        "3月8日"
    );
    assert_eq!(
        format_date_with_optional_year("2025-03-08", "2026-12-22", Locale::Zh, Ymd, SHORT),
        "2025年3月8日"
    );
    assert_eq!(
        format_date_with_optional_year("2025-03-08", "2026-12-22", Locale::Zh, Mdy, SHORT),
        "3月8日, 2025"
    );
    assert_eq!(
        format_date_with_optional_year("2026-03-08", "2026-12-22", Locale::En, Mdy, SHORT),
        "Mar 8"
    );
    assert_eq!(
        format_date_with_optional_year("2025-03-08", "2026-12-22", Locale::En, Dmy, SHORT),
        "8 Mar 2025"
    );
    assert_eq!(
        format_date_with_optional_year("2025-03-08", "2026-12-22", Locale::En, Ymd, SHORT),
        "2025 Mar 8"
    );
}

// web test: "日期 + 星期"
#[test]
fn date_with_weekday() {
    use DateFieldOrder::{Dmy, Mdy, Ymd};

    assert_eq!(
        format_date_with_weekday("2026-12-22", Locale::Zh, Ymd, Default::default()),
        "12月22日 星期二"
    );
    assert_eq!(
        format_date_with_weekday("2026-12-22", Locale::Zh, Dmy, Default::default()),
        "22日 12月 星期二"
    );
    assert_eq!(
        format_date_with_weekday("2026-12-22", Locale::En, Mdy, Default::default()),
        "Tue, Dec 22"
    );
    assert_eq!(
        format_date_with_weekday("2026-12-22", Locale::En, Dmy, Default::default()),
        "Tue, 22 Dec"
    );
    let long_options = DateWithWeekdayOptions {
        weekday: Some(DateWeekdayStyle::Long),
        month: Some(DateMonthStyle::Long),
        include_year: Some(true),
    };
    assert_eq!(
        format_date_with_weekday("2026-12-22", Locale::En, Mdy, long_options),
        "Tuesday, December 22, 2026"
    );
    assert_eq!(
        format_date_with_weekday("2026-12-22", Locale::En, Dmy, long_options),
        "Tuesday, 22 December 2026"
    );
    assert_eq!(
        format_date_with_weekday("2026-12-22", Locale::En, Ymd, long_options),
        "Tuesday, 2026 December 22"
    );
}

// web test: "月年标题与星期列头跟随界面语言"
#[test]
fn month_year_and_weekday_headers_follow_locale() {
    assert_eq!(
        format_month_year("2026-12-22", Locale::Zh, LONG),
        "2026年12月"
    );
    assert_eq!(
        format_month_year("2026-12-22", Locale::En, LONG),
        "December 2026"
    );
    assert_eq!(
        format_month_year("2026-12-22", Locale::En, SHORT),
        "Dec 2026"
    );
    assert_eq!(
        get_weekday_header_labels(Locale::Zh, WeekStart::Monday),
        vec!["周一", "周二", "周三", "周四", "周五", "周六", "周日"]
    );
    assert_eq!(
        get_weekday_header_labels(Locale::En, WeekStart::Monday),
        vec!["Mon", "Tue", "Wed", "Thu", "Fri", "Sat", "Sun"]
    );
    assert_eq!(
        get_weekday_header_labels(Locale::Zh, WeekStart::Sunday),
        vec!["周日", "周一", "周二", "周三", "周四", "周五", "周六"]
    );
    assert_eq!(
        get_weekday_header_labels(Locale::En, WeekStart::Saturday),
        vec!["Sat", "Sun", "Mon", "Tue", "Wed", "Thu", "Fri"]
    );
    let date = NaiveDate::from_ymd_opt(2026, 12, 22).unwrap();
    assert_eq!(format_weekday_short(date, Locale::Zh), "周二");
    assert_eq!(format_weekday_short(date, Locale::En), "Tue");
}

// web test: "周视图标题压缩重复年月并遵循字段顺序"
#[test]
fn week_range_compresses_repeated_year_month_and_respects_order() {
    use DateFieldOrder::{Dmy, Mdy, Ymd};

    let zh = |start, end, order| format_week_range(start, end, Locale::Zh, order);
    let en = |start, end, order| format_week_range(start, end, Locale::En, order);

    assert_eq!(zh("2026-12-21", "2026-12-27", Ymd), "2026年12月21日 – 27日");
    assert_eq!(
        zh("2026-12-28", "2027-01-03", Ymd),
        "2026年12月28日 – 2027年1月3日"
    );
    assert_eq!(zh("2026-12-21", "2026-12-27", Mdy), "12月21日 – 27日, 2026");
    assert_eq!(zh("2026-12-28", "2026-12-31", Mdy), "12月28日 – 31日, 2026");
    assert_eq!(zh("2026-12-21", "2026-12-27", Dmy), "21日 – 27日 12月 2026");
    assert_eq!(
        zh("2026-12-28", "2027-01-03", Dmy),
        "28日 12月 2026 – 3日 1月 2027"
    );

    assert_eq!(en("2026-12-21", "2026-12-27", Mdy), "Dec 21 – 27, 2026");
    assert_eq!(
        en("2026-12-28", "2027-01-03", Mdy),
        "Dec 28, 2026 – Jan 3, 2027"
    );
    assert_eq!(en("2026-12-21", "2026-12-27", Dmy), "21 – 27 Dec 2026");
    assert_eq!(
        en("2026-12-28", "2027-01-03", Dmy),
        "28 Dec 2026 – 3 Jan 2027"
    );
    assert_eq!(en("2026-12-21", "2026-12-27", Ymd), "2026 Dec 21 – 27");
    assert_eq!(en("2026-12-21", "2026-12-31", Ymd), "2026 Dec 21 – 31");
    assert_eq!(
        en("2026-12-28", "2027-01-03", Ymd),
        "2026 Dec 28 – 2027 Jan 3"
    );
}
