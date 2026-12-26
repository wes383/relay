//! Chinese recurrence phrases and stop conditions.

use super::common::*;
use crate::logic::recurrence::RecurrenceFreq;

fn assert_recurrence(
    input: &str,
    expected_title: &str,
    date: &str,
    expected_rule: &RecurrenceRule,
) {
    let parsed = p(input);
    assert_eq!(parsed.clean_title, expected_title, "input={input}");
    assert_eq!(parsed.due_date.as_deref(), Some(date), "input={input}");
    assert_eq!(
        parsed.recurrence.as_ref(),
        Some(expected_rule),
        "input={input}"
    );
}

#[test]
fn zh_daily_rules() {
    let daily_one = rule(RecurrenceFreq::Daily, 1);
    assert_recurrence("每天跑步", "跑步", "2026-12-25", &daily_one);
    assert_recurrence("每日跑步", "跑步", "2026-12-25", &daily_one);
    assert_recurrence("天天跑步", "跑步", "2026-12-25", &daily_one);
    assert_recurrence(
        "每2天浇花",
        "浇花",
        "2026-12-25",
        &rule(RecurrenceFreq::Daily, 2),
    );
    assert_recurrence(
        "每两天浇花",
        "浇花",
        "2026-12-25",
        &rule(RecurrenceFreq::Daily, 2),
    );
    assert_recurrence(
        "每隔2天浇花",
        "浇花",
        "2026-12-25",
        &rule(RecurrenceFreq::Daily, 2),
    );
    assert_recurrence(
        "每隔一天浇花",
        "浇花",
        "2026-12-25",
        &rule(RecurrenceFreq::Daily, 2),
    );
    assert_recurrence(
        "隔天浇花",
        "浇花",
        "2026-12-25",
        &rule(RecurrenceFreq::Daily, 2),
    );
    assert_recurrence(
        "隔两天浇花",
        "浇花",
        "2026-12-25",
        &rule(RecurrenceFreq::Daily, 3),
    );
}

#[test]
fn zh_daily_rules_with_times() {
    let parsed = p("每天下午3点跑步");
    assert_eq!(parsed.clean_title, "跑步");
    assert_eq!(parsed.due_date.as_deref(), Some("2026-12-25"));
    assert_eq!(parsed.due_time.as_deref(), Some("15:00"));
    assert_eq!(parsed.recurrence, Some(rule(RecurrenceFreq::Daily, 1)));

    let parsed = p("每天9点跑步");
    assert_eq!(parsed.clean_title, "跑步");
    assert_eq!(parsed.due_date.as_deref(), Some("2026-12-26"));
    assert_eq!(parsed.due_time.as_deref(), Some("09:00"));
}

#[test]
fn zh_weekly_rules_and_weekday_lists() {
    assert_recurrence("每周开会", "开会", "2026-12-25", &weekly(1, &[]));
    assert_recurrence("每周一开会", "开会", "2026-12-28", &weekly(1, &[1]));
    assert_recurrence("每周二开会", "开会", "2026-12-29", &weekly(1, &[2]));
    assert_recurrence("每周五开会", "开会", "2026-12-25", &weekly(1, &[5]));
    assert_recurrence("每周日开会", "开会", "2026-12-27", &weekly(1, &[0]));
    assert_recurrence(
        "每周一三五开会",
        "开会",
        "2026-12-25",
        &weekly(1, &[1, 3, 5]),
    );
    assert_recurrence(
        "每周一、三、五开会",
        "开会",
        "2026-12-25",
        &weekly(1, &[1, 3, 5]),
    );
    assert_recurrence(
        "每周一、周三、周五开会",
        "开会",
        "2026-12-25",
        &weekly(1, &[1, 3, 5]),
    );
    assert_recurrence(
        "每周一和周三开会",
        "开会",
        "2026-12-28",
        &weekly(1, &[1, 3]),
    );
    assert_recurrence(
        "每周一/三/五开会",
        "开会",
        "2026-12-25",
        &weekly(1, &[1, 3, 5]),
    );
    assert_recurrence("每星期一周会", "周会", "2026-12-28", &weekly(1, &[1]));
    assert_recurrence("每礼拜二交作业", "交作业", "2026-12-29", &weekly(1, &[2]));
    assert_recurrence("每两周开会", "开会", "2026-12-25", &weekly(2, &[]));
    assert_recurrence("每两个星期开会", "开会", "2026-12-25", &weekly(2, &[]));
    assert_recurrence("每隔一周开会", "开会", "2026-12-25", &weekly(2, &[]));
    assert_recurrence("隔周开会", "开会", "2026-12-25", &weekly(2, &[]));
    assert_recurrence("隔两周开会", "开会", "2026-12-25", &weekly(3, &[]));
    assert_recurrence("每周末买菜", "买菜", "2026-12-26", &weekly(1, &[0, 6]));
    assert_recurrence("每个周末买菜", "买菜", "2026-12-26", &weekly(1, &[0, 6]));
}

#[test]
fn zh_weekly_times_anchor_forward() {
    let mut expected = weekly(1, &[5]);
    let parsed = p("每周五下午3点站会");
    assert_eq!(parsed.clean_title, "站会");
    assert_eq!(parsed.due_date.as_deref(), Some("2026-12-25"));
    assert_eq!(parsed.due_time.as_deref(), Some("15:00"));
    assert_eq!(parsed.recurrence.as_ref(), Some(&expected));

    let parsed = p("每周五早上9点站会");
    assert_eq!(parsed.due_date.as_deref(), Some("2027-01-01"));
    assert_eq!(parsed.due_time.as_deref(), Some("09:00"));
    assert_eq!(parsed.recurrence.as_ref(), Some(&expected));

    expected = weekly(1, &[3]);
    let parsed = p("每周三3点开会");
    assert_eq!(parsed.due_date.as_deref(), Some("2026-12-30"));
    assert_eq!(parsed.due_time.as_deref(), Some("03:00"));
    assert_eq!(parsed.recurrence.as_ref(), Some(&expected));

    // "每周三点" is every week at 3 o'clock, not every Wednesday.
    let parsed = p("每周三点开会");
    assert_eq!(parsed.clean_title, "开会");
    assert_eq!(parsed.due_date.as_deref(), Some("2027-01-01"));
    assert_eq!(parsed.due_time.as_deref(), Some("03:00"));
    assert_eq!(parsed.recurrence, Some(weekly(1, &[])));

    let parsed = p("每周三下午三点开会");
    assert_eq!(parsed.due_date.as_deref(), Some("2026-12-30"));
    assert_eq!(parsed.due_time.as_deref(), Some("15:00"));
    assert_eq!(parsed.recurrence.as_ref(), Some(&expected));
}

#[test]
fn zh_workdays_and_ranges() {
    let workdays = weekly(1, &[1, 2, 3, 4, 5]);
    assert_recurrence("工作日早上9点站会", "站会", "2026-12-28", &workdays);
    let parsed = p("工作日早上9点站会");
    assert_eq!(parsed.due_time.as_deref(), Some("09:00"));
    assert_recurrence("每个工作日站会", "站会", "2026-12-25", &workdays);
    assert_recurrence("每工作日站会", "站会", "2026-12-25", &workdays);
    assert_recurrence("工作日 站会", "站会", "2026-12-25", &workdays);
    assert_recurrence("周一到周五上班", "上班", "2026-12-25", &workdays);
    assert_recurrence("周一至周五上班", "上班", "2026-12-25", &workdays);
    assert_recurrence("星期一到星期五上班", "上班", "2026-12-25", &workdays);
    assert_recurrence("每周一到周五上班", "上班", "2026-12-25", &workdays);
    assert_recurrence(
        "周一到周三值班",
        "值班",
        "2026-12-28",
        &weekly(1, &[1, 2, 3]),
    );
    assert_title("写工作日志", "写工作日志");
    assert_title("整理工作日志", "整理工作日志");
}

#[test]
fn zh_monthly_rules() {
    assert_recurrence("每月还信用卡", "还信用卡", "2026-12-25", &monthly(1, None));
    assert_recurrence("每个月交水费", "交水费", "2026-12-25", &monthly(1, None));
    assert_recurrence(
        "每月1号交房租",
        "交房租",
        "2027-01-01",
        &monthly(1, Some(1)),
    );
    assert_recurrence("每月31号对账", "对账", "2026-12-31", &monthly(1, Some(31)));
    assert_recurrence("每月月底总结", "总结", "2026-12-31", &monthly(1, Some(31)));
    assert_recurrence("每月底总结", "总结", "2026-12-31", &monthly(1, Some(31)));
    assert_recurrence(
        "每月最后一天总结",
        "总结",
        "2026-12-31",
        &monthly(1, Some(31)),
    );
    assert_recurrence("每2个月体检", "体检", "2026-12-25", &monthly(2, None));
    assert_recurrence("每两个月体检", "体检", "2026-12-25", &monthly(2, None));
    assert_recurrence("每隔两个月体检", "体检", "2026-12-25", &monthly(2, None));
    assert_recurrence("每2个月1号体检", "体检", "2027-01-01", &monthly(2, Some(1)));
    assert_title("每月5次打卡", "每月5次打卡");
}

#[test]
fn zh_yearly_rules() {
    assert_recurrence("每年交保险", "交保险", "2026-12-25", &yearly(1, None));
    assert_recurrence("每一年交保险", "交保险", "2026-12-25", &yearly(1, None));
    assert_recurrence("每年一次体检", "体检", "2026-12-25", &yearly(1, None));
    assert_recurrence(
        "每年12月31日跨年",
        "跨年",
        "2026-12-31",
        &yearly(1, Some(31)),
    );
    assert_recurrence("每年1月1日许愿", "许愿", "2027-01-01", &yearly(1, Some(1)));
    assert_recurrence(
        "每年2月29日纪念",
        "纪念",
        "2027-02-28",
        &yearly(1, Some(29)),
    );
    assert_recurrence("每2年换护照", "换护照", "2026-12-25", &yearly(2, None));
    assert_title("每年级活动", "每年级活动");
    assert_title("每年13月1日", "每年13月1日");
    assert_title("每年2月30日", "每年2月30日");
}

#[test]
fn zh_stop_conditions() {
    let parsed = p("每周一开会 共5次");
    assert_eq!(parsed.clean_title, "开会");
    assert_eq!(parsed.due_date.as_deref(), Some("2026-12-28"));
    let mut expected = weekly(1, &[1]);
    expected.max_occurrences = Some(5);
    assert_eq!(parsed.recurrence, Some(expected));

    for input in [
        "每天跑步 到12月31日为止",
        "每天跑步 截止12月31日",
        "每天跑步 截至12月31日",
        "每天跑步 12月31日截止",
        "每天跑步 直到12月31日",
        "每天跑步 截止到12月31日",
        "每天跑步 until Dec 31",
        "每天跑步 共3次 到12月31日为止",
    ] {
        let parsed = p(input);
        assert_eq!(parsed.clean_title, "跑步", "input={input}");
        let mut rule = rule(RecurrenceFreq::Daily, 1);
        rule.end_date = Some("2026-12-31".into());
        if input.contains("共3次") {
            rule.max_occurrences = Some(3);
        }
        assert_eq!(parsed.recurrence, Some(rule), "input={input}");
    }

    let parsed = p("每周一开会 总共3次");
    let mut expected = weekly(1, &[1]);
    expected.max_occurrences = Some(3);
    assert_eq!(parsed.clean_title, "开会");
    assert_eq!(parsed.recurrence, Some(expected));
    let parsed = p("每天跑步 截止到下周五");
    let mut expected = rule(RecurrenceFreq::Daily, 1);
    expected.end_date = Some("2027-01-01".into());
    assert_eq!(parsed.recurrence, Some(expected));
}

#[test]
fn zh_invalid_stop_date_is_not_removed() {
    let parsed = p("每天跑步 截止2026-12-20");
    assert_eq!(parsed.due_date.as_deref(), Some("2026-12-25"), "input bug");
    assert_eq!(parsed.recurrence, Some(rule(RecurrenceFreq::Daily, 1)));
    assert_eq!(parsed.clean_title, "跑步 截止2026-12-20");
}

#[test]
fn zh_recurrence_conflicts_and_explicit_dates() {
    let parsed = p("每天 每周一开会");
    assert_eq!(parsed.due_date.as_deref(), Some("2026-12-25"));
    assert_eq!(parsed.recurrence, Some(rule(RecurrenceFreq::Daily, 1)));
    assert_eq!(parsed.clean_title, "每周一开会");

    let parsed = p("每周一 1月5日开会");
    assert_eq!(parsed.clean_title, "开会");
    assert_eq!(parsed.due_date.as_deref(), Some("2027-01-05"));
    assert_eq!(parsed.recurrence, Some(weekly(1, &[1])));
}
