use crate::logic::date_format::{
    DateFieldOrder, format_date_with_optional_year, format_date_with_weekday, format_full_date,
    format_month_day,
};
use crate::logic::i18n::Locale;
use crate::logic::recurrence::{
    RecurrenceFreq, RecurrenceRule, describe_recurrence, get_recurrence_preset_options,
    get_weekday_picker_options,
};
use crate::logic::workspace_data::{
    Task, TaskPriority, format_due_long, format_due_short, get_completed_sort_options,
    get_group_by_options, get_priority_options, get_sort_options, get_workspace_nav,
};

fn base_task() -> Task {
    Task {
        id: "t".to_string(),
        title: "x".to_string(),
        description: String::new(),
        list_id: "life".to_string(),
        due_date: None,
        due_time: None,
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

// describe("英文文案与格式化")
// web test: "日期格式化"
#[test]
fn english_date_formatting() {
    assert_eq!(
        format_month_day(
            "2026-03-08",
            Locale::En,
            DateFieldOrder::Mdy,
            crate::logic::date_format::DateMonthStyle::Short
        ),
        "Mar 8"
    );
    assert_eq!(
        format_full_date(
            "2026-03-08",
            Locale::En,
            DateFieldOrder::Mdy,
            crate::logic::date_format::DateMonthStyle::Short
        ),
        "Mar 8, 2026"
    );
    assert_eq!(
        format_date_with_optional_year(
            "2026-03-08",
            "2026-12-22",
            Locale::En,
            DateFieldOrder::Mdy,
            crate::logic::date_format::DateMonthStyle::Short
        ),
        "Mar 8"
    );
    assert_eq!(
        format_date_with_optional_year(
            "2025-03-08",
            "2026-12-22",
            Locale::En,
            DateFieldOrder::Mdy,
            crate::logic::date_format::DateMonthStyle::Short
        ),
        "Mar 8, 2025"
    );
    assert_eq!(
        format_date_with_weekday(
            "2026-12-22",
            Locale::En,
            DateFieldOrder::Mdy,
            Default::default()
        ),
        "Tue, Dec 22"
    );
}

// web test: "到期时间文案"
#[test]
fn english_due_date_text() {
    let today = "2026-12-22";
    let due = |date: &str| {
        let mut task = base_task();
        task.due_date = Some(date.to_string());
        task
    };
    assert_eq!(
        format_due_short(&base_task(), today, Locale::En, DateFieldOrder::Mdy),
        "No date"
    );
    assert_eq!(
        format_due_short(&due("2026-12-20"), today, Locale::En, DateFieldOrder::Mdy),
        "Overdue"
    );
    assert_eq!(
        format_due_long(&due("2026-12-20"), today, Locale::En, DateFieldOrder::Mdy),
        "Overdue · Dec 20"
    );
    assert_eq!(
        format_due_short(&due("2026-12-22"), today, Locale::En, DateFieldOrder::Mdy),
        "Today"
    );
    assert_eq!(
        format_due_short(&due("2026-12-23"), today, Locale::En, DateFieldOrder::Mdy),
        "Tomorrow"
    );
    let mut done = due("2026-12-21");
    done.done = true;
    assert_eq!(
        format_due_short(&done, today, Locale::En, DateFieldOrder::Mdy),
        "Yesterday"
    );
}

// web test: "选项 getter"
#[test]
fn english_option_getters() {
    let descriptions: Vec<&str> = get_priority_options(Locale::En)
        .iter()
        .map(|item| item.description)
        .collect();
    assert_eq!(descriptions, vec!["Highest", "High", "Medium", "Low"]);
    assert_eq!(get_group_by_options(Locale::En)[0].label, "By date");
    assert_eq!(get_sort_options(Locale::En)[0].label, "Due date");
    assert_eq!(get_completed_sort_options(Locale::En)[0].label, "Completed");
    assert_eq!(get_workspace_nav(Locale::En)[2].label, "Completed");
    assert_eq!(
        get_recurrence_preset_options(Locale::En)[0].label,
        "Does not repeat"
    );
    let weekday_options = get_weekday_picker_options(Locale::En);
    let weekday = &weekday_options[0];
    assert_eq!(weekday.value, 1);
    assert_eq!(weekday.label, "Monday");
    assert_eq!(weekday.short_label, "M");
}

fn rule(
    freq: RecurrenceFreq,
    interval: u32,
    weekdays: Option<Vec<u8>>,
    end_date: Option<&str>,
    max_occurrences: Option<u32>,
) -> RecurrenceRule {
    RecurrenceRule {
        freq,
        interval,
        weekdays,
        anchor_day: None,
        end_date: end_date.map(str::to_string),
        max_occurrences,
    }
}

// web test: "循环规则描述"
#[test]
fn english_recurrence_descriptions() {
    assert_eq!(
        describe_recurrence(None, Locale::En, None),
        "Does not repeat"
    );
    assert_eq!(
        describe_recurrence(
            Some(&rule(RecurrenceFreq::Daily, 1, None, None, None)),
            Locale::En,
            None
        ),
        "Daily"
    );
    assert_eq!(
        describe_recurrence(
            Some(&rule(RecurrenceFreq::Daily, 3, None, None, None)),
            Locale::En,
            None
        ),
        "Every 3 days"
    );
    assert_eq!(
        describe_recurrence(
            Some(&rule(
                RecurrenceFreq::Weekly,
                1,
                Some(vec![1, 2, 3, 4, 5]),
                None,
                None
            )),
            Locale::En,
            None
        ),
        "Weekdays"
    );
    assert_eq!(
        describe_recurrence(
            Some(&rule(
                RecurrenceFreq::Weekly,
                2,
                Some(vec![1, 3]),
                None,
                None
            )),
            Locale::En,
            None
        ),
        "Every 2 weeks on Mon, Wed"
    );
    assert_eq!(
        describe_recurrence(
            Some(&rule(RecurrenceFreq::Monthly, 1, None, None, Some(1))),
            Locale::En,
            None
        ),
        "Monthly · 1 time"
    );
    assert_eq!(
        describe_recurrence(
            Some(&rule(
                RecurrenceFreq::Yearly,
                1,
                None,
                Some("2027-01-01"),
                None
            )),
            Locale::En,
            None
        ),
        "Yearly · until 2027-01-01"
    );
}
