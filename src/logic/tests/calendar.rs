use crate::logic::calendar::{
    CalendarCellKind, CalendarDropTarget, CalendarDropTime, CalendarMode, MONTH_MIN_ROW_HEIGHT,
    MONTH_WEEKDAY_HEADER_HEIGHT, drop_calendar_task, focus_minutes, format_timeline_time,
    layout_timeline_tasks, month_row_height, month_task_limits, month_weeks, parse_timeline_time,
    preview_card_width, resolve_calendar_date_drop, resolve_calendar_unscheduled_drop,
    shift_anchor, shift_month_anchor, snap_timeline_minutes, timeline_days, timeline_scroll_top,
    timeline_time_from_y, week_days,
};
use crate::logic::week_start::WeekStart;
use crate::logic::workspace_data::{Task, TaskPriority};

fn task(id: &str, title: &str, date: Option<&str>, time: Option<&str>) -> Task {
    Task {
        id: id.to_string(),
        title: title.to_string(),
        description: String::new(),
        list_id: "work".to_string(),
        due_date: date.map(str::to_string),
        due_time: time.map(str::to_string),
        reminder_lead_minutes: None,
        reminder_fired_key: None,
        priority: TaskPriority::P4,
        subtasks: Vec::new(),
        recurrence: None,
        recurrence_index: None,
        series_id: None,
        done: false,
        completed_at: None,
        created_at: 0,
    }
}

#[test]
fn month_weeks_pads_to_week_start() {
    let weeks = month_weeks("2026-12-20", WeekStart::Monday);
    assert_eq!(weeks.len(), 5);
    assert_eq!(weeks[0][0].date_key, "2026-11-30");
    assert!(!weeks[0][0].in_month);
    assert_eq!(weeks[0][1].date_key, "2026-12-01");
    assert!(weeks[0][1].in_month);
    assert_eq!(weeks[4][6].date_key, "2027-01-03");
    assert!(!weeks[4][6].in_month);
    let in_month = weeks.iter().flatten().filter(|day| day.in_month).count();
    assert_eq!(in_month, 31);
}

#[test]
fn month_weeks_respects_sunday_week_start() {
    let weeks = month_weeks("2026-12-20", WeekStart::Sunday);
    assert_eq!(weeks[0][0].date_key, "2026-11-29");
    assert_eq!(weeks[0][1].date_key, "2026-11-30");
    assert_eq!(weeks[0][2].date_key, "2026-12-01");
    assert_eq!(weeks[4][6].date_key, "2027-01-02");
}

#[test]
fn shift_month_anchor_clamps_day_and_crosses_year() {
    assert_eq!(shift_month_anchor("2026-01-31", 1), "2026-02-28");
    assert_eq!(shift_month_anchor("2026-12-15", 1), "2027-01-15");
    assert_eq!(shift_month_anchor("2026-03-31", -1), "2026-02-28");
    assert_eq!(shift_month_anchor("2027-01-15", -1), "2026-12-15");
    assert_eq!(shift_month_anchor("2024-02-29", 12), "2025-02-28");
}

#[test]
fn shift_anchor_follows_mode_granularity() {
    let monday = WeekStart::Monday;
    assert_eq!(
        shift_anchor("2026-03-31", CalendarMode::Month, -1, monday),
        "2026-02-28"
    );
    assert_eq!(
        shift_anchor("2026-12-30", CalendarMode::Week, 1, monday),
        "2027-01-06"
    );
    assert_eq!(
        shift_anchor("2026-12-31", CalendarMode::Day, 1, monday),
        "2027-01-01"
    );
}

#[test]
fn week_and_timeline_days_respect_week_start() {
    assert_eq!(
        week_days("2026-12-23", WeekStart::Monday),
        vec![
            "2026-12-21",
            "2026-12-22",
            "2026-12-23",
            "2026-12-24",
            "2026-12-25",
            "2026-12-26",
            "2026-12-27"
        ]
    );
    assert_eq!(week_days("2026-12-23", WeekStart::Sunday)[0], "2026-12-20");
    assert_eq!(
        timeline_days("2026-12-23", CalendarMode::Day, WeekStart::Monday),
        vec!["2026-12-23"]
    );
    assert!(timeline_days("2026-12-23", CalendarMode::Month, WeekStart::Monday).is_empty());
}

#[test]
fn timeline_time_parse_snap_and_format() {
    assert_eq!(parse_timeline_time(Some("09:30")), Some(570));
    assert_eq!(parse_timeline_time(Some("9:05")), Some(545));
    assert_eq!(parse_timeline_time(Some("")), None);
    assert_eq!(parse_timeline_time(None), None);
    assert_eq!(parse_timeline_time(Some("25:00")), Some(23 * 60 + 59));
    assert_eq!(snap_timeline_minutes(0.0), 0);
    assert_eq!(snap_timeline_minutes(14.9), 0);
    assert_eq!(snap_timeline_minutes(15.0), 30);
    assert_eq!(snap_timeline_minutes(1439.0), 23 * 60 + 30);
    assert_eq!(format_timeline_time(570), "09:30");
    assert_eq!(format_timeline_time(1410), "23:30");
    assert_eq!(timeline_time_from_y(0.0), "00:00");
    assert_eq!(timeline_time_from_y(450.0), "07:30");
    assert_eq!(timeline_time_from_y(1439.0), "23:30");
}

#[test]
fn timeline_layout_clusters_overlaps_into_lanes() {
    let tasks = vec![
        task("a", "Alpha", Some("2026-12-23"), Some("09:00")),
        task("b", "Beta", Some("2026-12-23"), Some("09:00")),
        task("c", "Gamma", Some("2026-12-23"), Some("09:30")),
        task("d", "Delta", Some("2026-12-23"), Some("10:00")),
        task("e", "No time", Some("2026-12-23"), None),
    ];
    let laid_out = layout_timeline_tasks(&tasks);
    let summary: Vec<(&str, i32, usize, usize)> = laid_out
        .iter()
        .map(|item| (item.task.id.as_str(), item.minutes, item.lane, item.lanes))
        .collect();
    assert_eq!(
        summary,
        vec![
            ("a", 540, 0, 2),
            ("b", 540, 1, 2),
            ("c", 570, 0, 1),
            ("d", 600, 0, 1)
        ]
    );
}

#[test]
fn focus_minutes_prefers_early_task_then_now() {
    let keys = vec!["2026-12-23".to_string()];
    let tasks = vec![
        task("a", "Early", Some("2026-12-23"), Some("06:30")),
        task("b", "Late", Some("2026-12-24"), Some("05:00")),
    ];
    assert_eq!(focus_minutes(&tasks, &keys, "2026-12-23", Some(600)), 390);
    let late_only = vec![task("c", "Nine", Some("2026-12-23"), Some("09:00"))];
    assert_eq!(
        focus_minutes(&late_only, &keys, "2026-12-23", Some(600)),
        480
    );
    assert_eq!(
        focus_minutes(&[] as &[Task], &keys, "2026-12-23", Some(600)),
        600
    );
    assert_eq!(
        focus_minutes(&[] as &[Task], &keys, "2026-12-26", Some(600)),
        480
    );
    assert_eq!(timeline_scroll_top(600), 480.0);
    assert_eq!(timeline_scroll_top(90), 0.0);
}

#[test]
fn month_limits_match_desktop_cell_geometry() {
    assert_eq!(month_task_limits(104.0), (3, 2));
    assert_eq!(month_task_limits(126.0), (4, 3));
    assert_eq!(month_task_limits(80.0), (2, 1));
    // The compact 3 px bottom padding lets a typical 139 px cell show four
    // chips plus an 18 px "+N more" row instead of only three chips.
    assert_eq!(month_task_limits(139.0), (4, 4));
    // At 141 px five chips alone fit, and 142 px still leaves room for "+N more".
    assert_eq!(month_task_limits(141.5), (5, 4));
    assert_eq!(month_task_limits(142.0), (5, 4));
}

#[test]
fn month_row_height_fits_the_calendar_body_without_overflow() {
    let body_height = 768.0;
    for row_count in 4..=6 {
        let row = month_row_height(body_height, row_count);
        assert!(row > MONTH_MIN_ROW_HEIGHT);
        let card_height = 2.0
            + MONTH_WEEKDAY_HEADER_HEIGHT
            + 1.0
            + row * row_count as f32
            + (row_count - 1) as f32;
        let total = card_height + 8.0 + 12.0;
        assert!(
            (total - body_height).abs() < 0.01,
            "rows={row_count} total={total} body={body_height}"
        );
    }
    assert_eq!(month_row_height(300.0, 6), MONTH_MIN_ROW_HEIGHT);
}

#[test]
fn date_drop_resolution_handles_month_all_day_and_timed() {
    let unscheduled = task("u", "Unscheduled", None, None);
    let month =
        resolve_calendar_date_drop(&unscheduled, "2026-12-23", CalendarCellKind::Month, 0.0)
            .expect("date changed");
    assert_eq!(
        month,
        CalendarDropTarget::Date {
            date_key: "2026-12-23".to_string(),
            time: CalendarDropTime::Keep
        }
    );
    let update = drop_calendar_task(&month);
    assert_eq!(update.due_date, Some(Some("2026-12-23".to_string())));
    assert_eq!(update.due_time, None);

    let timed = task("t", "Timed", Some("2026-12-23"), Some("09:00"));
    assert!(
        resolve_calendar_date_drop(&timed, "2026-12-23", CalendarCellKind::Month, 0.0).is_none()
    );
    assert_eq!(
        resolve_calendar_date_drop(&timed, "2026-12-23", CalendarCellKind::AllDay, 0.0),
        Some(CalendarDropTarget::Date {
            date_key: "2026-12-23".to_string(),
            time: CalendarDropTime::AllDay
        })
    );
    assert_eq!(
        resolve_calendar_date_drop(&timed, "2026-12-23", CalendarCellKind::Timed, 570.0),
        Some(CalendarDropTarget::Date {
            date_key: "2026-12-23".to_string(),
            time: CalendarDropTime::At("09:30".to_string())
        })
    );
    let all_day_update = drop_calendar_task(&CalendarDropTarget::Date {
        date_key: "2026-12-24".to_string(),
        time: CalendarDropTime::AllDay,
    });
    assert_eq!(all_day_update.due_time, Some(None));
    let timed_update = drop_calendar_task(&CalendarDropTarget::Date {
        date_key: "2026-12-24".to_string(),
        time: CalendarDropTime::At("10:30".to_string()),
    });
    assert_eq!(timed_update.due_time, Some(Some("10:30".to_string())));
}

#[test]
fn unscheduled_drop_clears_due_fields() {
    let scheduled = task("s", "Scheduled", Some("2026-12-23"), Some("09:00"));
    let unscheduled = task("u", "Unscheduled", None, None);
    assert_eq!(
        resolve_calendar_unscheduled_drop(&scheduled),
        Some(CalendarDropTarget::Unscheduled)
    );
    assert!(resolve_calendar_unscheduled_drop(&unscheduled).is_none());
    let update = drop_calendar_task(&CalendarDropTarget::Unscheduled);
    assert_eq!(update.due_date, Some(None));
    assert_eq!(update.due_time, None);
}

#[test]
fn preview_card_width_follows_wide_sources_with_210_px_minimum() {
    assert_eq!(preview_card_width(120.0), 210.0);
    assert_eq!(preview_card_width(210.0), 210.0);
    assert_eq!(preview_card_width(860.0), 860.0);
    assert_eq!(preview_card_width(f32::NAN), 210.0);
    assert_eq!(preview_card_width(f32::INFINITY), 210.0);
}
