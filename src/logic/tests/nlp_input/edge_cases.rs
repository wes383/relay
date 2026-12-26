//! Boundary conditions, fallbacks, and configuration variations.

use super::common::*;
use crate::logic::nlp_input::ParsedSpanKind;
use crate::logic::week_start::WeekStart;

#[test]
fn empty_and_whitespace_inputs() {
    for input in ["", "   ", "\t\n"] {
        let parsed = p(input);
        assert_eq!(parsed.clean_title, "", "input={input:?}");
        assert_eq!(parsed.due_date, None);
        assert_eq!(parsed.due_time, None);
        assert_eq!(parsed.priority, None);
        assert_eq!(parsed.list_id, None);
        assert_eq!(parsed.recurrence, None);
        assert!(!parsed.has_recognition());
        assert!(parsed.spans.is_empty());
    }
}

#[test]
fn syntax_only_inputs_fall_back_to_original_title() {
    let parsed = p("#工作");
    assert_eq!(parsed.list_id.as_deref(), Some("work"));
    assert_eq!(parsed.clean_title, "#工作");
    assert!(parsed.spans.is_empty());

    let parsed = p("p1");
    assert_eq!(
        parsed.priority,
        Some(crate::logic::workspace_data::TaskPriority::P1)
    );
    assert_eq!(parsed.clean_title, "p1");
    assert!(parsed.spans.is_empty());

    let parsed = p("明天");
    assert_eq!(parsed.due_date.as_deref(), Some("2026-12-26"));
    assert_eq!(parsed.clean_title, "明天");
    assert!(parsed.spans.is_empty());
}

#[test]
fn long_titles_are_clamped() {
    let long = "a".repeat(80);
    let input = format!("{long} tomorrow");
    let parsed = p(&input);
    assert_eq!(parsed.clean_title.chars().count(), 50);
    assert_eq!(parsed.due_date.as_deref(), Some("2026-12-26"));

    let zh = "写".repeat(80);
    let input = format!("{zh} 明天");
    let parsed = p(&input);
    assert_eq!(parsed.clean_title.chars().count(), 50);
    assert_eq!(parsed.due_date.as_deref(), Some("2026-12-26"));
}

#[test]
fn repeated_dates_and_times_first_wins() {
    let parsed = p("明天 后天 开会");
    assert_eq!(parsed.clean_title, "后天 开会");
    assert_eq!(parsed.due_date.as_deref(), Some("2026-12-26"));

    let parsed = p("3pm 5pm call");
    assert_eq!(parsed.clean_title, "5pm call");
    assert_eq!(parsed.due_time.as_deref(), Some("15:00"));
}

#[test]
fn invalid_dates_are_left_alone() {
    let parsed = p("2月30日 开会");
    assert_eq!(parsed.due_date, None);
    assert!(parsed.clean_title.contains("开会"));

    let parsed = p("2026-13-01 开会");
    assert_eq!(parsed.due_date, None);
    assert!(parsed.clean_title.contains("开会"));

    let parsed = p("12月32日 开会");
    assert_eq!(parsed.due_date, None);
    assert!(parsed.clean_title.contains("开会"));
}

#[test]
fn invalid_times_are_left_alone() {
    for input in [
        "24点开会",
        "下午25点开会",
        "25:00开会",
        "9:75开会",
        "下午3点70分开会",
    ] {
        let parsed = p(input);
        assert_eq!(parsed.due_time, None, "input={input}");
        assert_eq!(parsed.due_date, None, "input={input}");
        assert_eq!(parsed.clean_title, input, "input={input}");
    }
}

#[test]
fn time_only_rolls_over_midnight() {
    let parsed = p_at("11pm 交报告", TODAY, 23 * 60 + 30, WeekStart::Monday);
    assert_eq!(parsed.due_date.as_deref(), Some("2026-12-26"));
    assert_eq!(parsed.due_time.as_deref(), Some("23:00"));
    assert_eq!(parsed.clean_title, "交报告");

    let parsed = p_at("12am 交报告", TODAY, 23 * 60, WeekStart::Monday);
    assert_eq!(parsed.due_date.as_deref(), Some("2026-12-26"));
    assert_eq!(parsed.due_time.as_deref(), Some("00:00"));

    let parsed = p_at("10:01 交报告", TODAY, 600, WeekStart::Monday);
    assert_eq!(parsed.due_date.as_deref(), Some("2026-12-25"));
    let parsed = p_at("09:59 交报告", TODAY, 600, WeekStart::Monday);
    assert_eq!(parsed.due_date.as_deref(), Some("2026-12-26"));
}

#[test]
fn explicit_date_wins_over_recurrence_anchor() {
    let parsed = p("明天 每天 跑步");
    assert_eq!(parsed.clean_title, "跑步");
    assert_eq!(parsed.due_date.as_deref(), Some("2026-12-26"));
    assert_eq!(
        parsed.recurrence,
        Some(rule(crate::logic::recurrence::RecurrenceFreq::Daily, 1))
    );
}

#[test]
fn multiple_recurrences_first_wins_rest_stays_in_title() {
    let parsed = p("每天 跑步 每周复盘");
    assert_eq!(parsed.clean_title, "跑步 每周复盘");
    assert_eq!(
        parsed.recurrence,
        Some(rule(crate::logic::recurrence::RecurrenceFreq::Daily, 1))
    );
    assert_eq!(parsed.due_date.as_deref(), Some("2026-12-25"));
}

#[test]
fn count_without_recurrence_is_not_stripped() {
    let parsed = p("喝水 3次");
    assert_eq!(parsed.recurrence, None);
    assert_eq!(parsed.clean_title, "喝水 3次");
}

#[test]
fn year_rollover_and_leap_day_with_different_today() {
    let parsed = p_at("明天开会", "2026-12-31", 600, WeekStart::Monday);
    assert_eq!(parsed.due_date.as_deref(), Some("2027-01-01"));

    let parsed = p_at("2月29日 纪念", "2027-12-25", 600, WeekStart::Monday);
    assert_eq!(parsed.due_date.as_deref(), Some("2028-02-29"));
}

#[test]
fn week_start_affects_weekend_resolution() {
    let monday = p_at("周末 爬山", "2026-12-23", 600, WeekStart::Monday);
    assert_eq!(monday.due_date.as_deref(), Some("2026-12-27"));
    let sunday = p_at("周末 爬山", "2026-12-23", 600, WeekStart::Sunday);
    assert_eq!(sunday.due_date.as_deref(), Some("2026-12-26"));
}

#[test]
fn byte_spans_point_into_the_original_input() {
    let input = "#工作 p1 明天下午3点 写周报";
    let parsed = p(input);
    assert_eq!(parsed.clean_title, "写周报");
    let kinds: Vec<ParsedSpanKind> = parsed.spans.iter().map(|s| s.kind).collect();
    assert_eq!(
        kinds,
        vec![
            ParsedSpanKind::List,
            ParsedSpanKind::Priority,
            ParsedSpanKind::Date,
            ParsedSpanKind::Time,
        ]
    );
    assert_eq!(&input[parsed.spans[0].start..parsed.spans[0].end], "#工作");
    assert_eq!(&input[parsed.spans[1].start..parsed.spans[1].end], "p1");
    let date_slice = &input[parsed.spans[2].start..parsed.spans[2].end];
    assert!(date_slice.starts_with("明天"));
    assert!(date_slice.ends_with("下午3点"));
    for span in &parsed.spans {
        assert!(span.start < span.end && span.end <= input.len());
        assert!(input.is_char_boundary(span.start));
        assert!(input.is_char_boundary(span.end));
    }
}

#[test]
fn invalid_context_today_defaults_to_plain_title() {
    let ctx = crate::logic::nlp_input::ParseContext {
        today: "not-a-date",
        now_minutes: 600,
        week_start: WeekStart::Monday,
        lists: &[],
    };
    let parsed = crate::logic::nlp_input::parse_task_input("明天开会 p1", &ctx);
    assert_eq!(parsed.clean_title, "明天开会 p1");
    assert_eq!(parsed.due_date, None);
    assert_eq!(parsed.priority, None);
}

#[test]
fn empty_list_context_still_parses_dates() {
    let ctx = crate::logic::nlp_input::ParseContext {
        today: TODAY,
        now_minutes: 600,
        week_start: WeekStart::Monday,
        lists: &[],
    };
    let parsed = crate::logic::nlp_input::parse_task_input("#工作 明天开会", &ctx);
    assert_eq!(parsed.list_id, None);
    assert_eq!(parsed.clean_title, "#工作 开会");
    assert_eq!(parsed.due_date.as_deref(), Some("2026-12-26"));
}

#[test]
fn punctuation_and_emoji_are_preserved_in_title() {
    let parsed = p("🎉 明天 3pm 庆祝！");
    assert_eq!(parsed.clean_title, "🎉 庆祝！");
    assert_eq!(parsed.due_date.as_deref(), Some("2026-12-26"));
    assert_eq!(parsed.due_time.as_deref(), Some("15:00"));

    let parsed = p("写周报，明天，p1");
    assert_eq!(parsed.clean_title, "写周报");
    assert_eq!(parsed.due_date.as_deref(), Some("2026-12-26"));
    assert_eq!(parsed.spans.len(), 2);
}
