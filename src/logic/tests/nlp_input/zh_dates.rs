//! Chinese date phrases: relative days, weekdays, month days, durations.

use super::common::*;
use crate::logic::week_start::WeekStart;

#[test]
fn zh_relative_day_words() {
    assert_date("今天交报告", "交报告", "2026-12-25");
    assert_date("今日交报告", "交报告", "2026-12-25");
    assert_date("明天交报告", "交报告", "2026-12-26");
    assert_date("明日交报告", "交报告", "2026-12-26");
    assert_date("后天交报告", "交报告", "2026-12-27");
    assert_date("大后天交报告", "交报告", "2026-12-28");
    assert_date("在明天交报告", "交报告", "2026-12-26");
    assert_date("于周三交报告", "交报告", "2026-12-30");
    assert_date("从明天开始交报告", "交报告", "2026-12-26");
    assert_date("交报告 周五前", "交报告", "2026-12-25");
    assert_date("明天起交报告", "交报告", "2026-12-26");
}

#[test]
fn zh_weekdays_bare_and_qualified() {
    // 2026-12-25 is Friday.
    assert_date("周一开会", "开会", "2026-12-28");
    assert_date("周二开会", "开会", "2026-12-29");
    assert_date("周三开会", "开会", "2026-12-30");
    assert_date("周四开会", "开会", "2026-12-31");
    assert_date("周五开会", "开会", "2026-12-25");
    assert_date("周六开会", "开会", "2026-12-26");
    assert_date("周日开会", "开会", "2026-12-27");
    assert_date("周天开会", "开会", "2026-12-27");
    assert_date("星期一开会", "开会", "2026-12-28");
    assert_date("礼拜五开会", "开会", "2026-12-25");
    assert_date("本周一开会", "开会", "2026-12-28");
    assert_date("这周周五开会", "开会", "2026-12-25");
    assert_date("本周六开会", "开会", "2026-12-26");
    assert_date("下周一开会", "开会", "2026-12-28");
    assert_date("下周五开会", "开会", "2027-01-01");
    assert_date("下周日开会", "开会", "2027-01-03");
    assert_date("下下周一开会", "开会", "2027-01-04");
    assert_date("下周开会", "开会", "2026-12-28");
    assert_date("下星期开会", "开会", "2026-12-28");
    assert_date("下礼拜开会", "开会", "2026-12-28");
}

#[test]
fn zh_week_start_changes_this_week_semantics() {
    // Sunday 2026-12-27 with Western Sunday-start week: "this Monday" has passed -> rolls forward.
    let r = p_at("本周一开会", "2026-12-27", NOW, WeekStart::Sunday);
    assert_eq!(r.due_date.as_deref(), Some("2026-12-28"));
    let r = p_at("本周日开会", "2026-12-27", NOW, WeekStart::Sunday);
    assert_eq!(r.due_date.as_deref(), Some("2026-12-27"));
    let r = p_at("下周一开会", "2026-12-27", NOW, WeekStart::Sunday);
    assert_eq!(r.due_date.as_deref(), Some("2027-01-04"));
    // Saturday-start week: 2026-12-26 is Saturday, this Sunday is 12-27.
    let r = p_at("本周日开会", "2026-12-26", NOW, WeekStart::Saturday);
    assert_eq!(r.due_date.as_deref(), Some("2026-12-27"));
    let r = p_at("本周六开会", "2026-12-26", NOW, WeekStart::Saturday);
    assert_eq!(r.due_date.as_deref(), Some("2026-12-26"));
}

#[test]
fn zh_weekend_phrases() {
    assert_date("周末买菜", "买菜", "2026-12-27");
    assert_date("本周末买菜", "买菜", "2026-12-27");
    assert_date("这周末买菜", "买菜", "2026-12-27");
    assert_date("下周末买菜", "买菜", "2027-01-03");
    let r = p_at("周末买菜", "2026-12-25", NOW, WeekStart::Sunday);
    assert_eq!(r.due_date.as_deref(), Some("2026-12-26"));
    let r = p_at("下周末买菜", "2026-12-25", NOW, WeekStart::Sunday);
    assert_eq!(r.due_date.as_deref(), Some("2027-01-02"));
}

#[test]
fn zh_month_day_without_year_rolls_forward() {
    assert_date("1月5日交报告", "交报告", "2027-01-05");
    assert_date("12月31日交报告", "交报告", "2026-12-31");
    assert_date("12月25号交报告", "交报告", "2026-12-25");
    assert_date("3月8日交报告", "交报告", "2027-03-08");
    assert_date("2月29日交报告", "交报告", "2028-02-29");
    assert_date("十二月三十一日交报告", "交报告", "2026-12-31");
    assert_date("一月五日交报告", "交报告", "2027-01-05");
    assert_date("2027年1月5日交报告", "交报告", "2027-01-05");
    assert_date("2026年12月31日交报告", "交报告", "2026-12-31");
    assert_date("2026-12-31交报告", "交报告", "2026-12-31");
    assert_date("2027/01/05交报告", "交报告", "2027-01-05");
    assert_date("2027-1-5交报告", "交报告", "2027-01-05");
}

#[test]
fn zh_relative_month_dates() {
    assert_date("下个月5号交报告", "交报告", "2027-01-05");
    assert_date("下月5日交报告", "交报告", "2027-01-05");
    assert_date("这个月31号交报告", "交报告", "2026-12-31");
    assert_date("本月28号交报告", "交报告", "2026-12-28");
    assert_date("下个月交报告", "交报告", "2027-01-01");
    assert_date("下月交报告", "交报告", "2027-01-01");
    assert_date("月底交报告", "交报告", "2026-12-31");
    assert_date("本月底交报告", "交报告", "2026-12-31");
    assert_date("这个月底交报告", "交报告", "2026-12-31");
    assert_date("下个月底交报告", "交报告", "2027-01-31");
    assert_date("下月底交报告", "交报告", "2027-01-31");
}

#[test]
fn zh_relative_durations() {
    assert_date("3天后交报告", "交报告", "2026-12-28");
    assert_date("3天之后交报告", "交报告", "2026-12-28");
    assert_date("三天以后交报告", "交报告", "2026-12-28");
    assert_date("1日后交报告", "交报告", "2026-12-26");
    assert_date("2周后交报告", "交报告", "2027-01-08");
    assert_date("两周之后交报告", "交报告", "2027-01-08");
    assert_date("一个星期后交报告", "交报告", "2027-01-01");
    assert_date("2个星期后交报告", "交报告", "2027-01-08");
    assert_date("三个礼拜后交报告", "交报告", "2027-01-15");
    assert_date("1个月后交报告", "交报告", "2027-01-25");
    assert_date("两个月后交报告", "交报告", "2027-02-25");
    assert_date("1年后交报告", "交报告", "2027-12-25");
    assert_date("3天内交报告", "交报告", "2026-12-28");
}

#[test]
fn zh_invalid_or_negative_dates_stay_in_title() {
    assert_title("2月30日交报告", "2月30日交报告");
    assert_title("13月1日交报告", "13月1日交报告");
    assert_title("2026年2月30日交报告", "2026年2月30日交报告");
    assert_title("下个月32号交报告", "下个月32号交报告");
    assert_title("3天交报告", "3天交报告");
    assert_title("2026年交报告", "2026年交报告");
    assert_title("周八开会", "周八开会");
}
