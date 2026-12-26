use super::*;
use crate::logic::i18n::Locale;
use crate::logic::recurrence::{RecurrenceFreq, RecurrenceRule, describe_recurrence};
use crate::logic::workspace_data::{
    SortKey, TabId, Task, TaskPriority, ViewMode, create_initial_data, format_due_long,
    format_due_short,
};
use crate::logic::workspace_view::{WorkspaceViewInput, derive_workspace_view};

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

// describe("日期字段顺序与界面语言独立")
// web test: "界面语言决定月份名称，日期格式只决定字段顺序"
#[test]
fn locale_controls_month_names_while_order_controls_fields() {
    use DateFieldOrder::{Dmy, Mdy, Ymd};

    let due = |date: &str| {
        let mut task = base_task();
        task.due_date = Some(date.to_string());
        task
    };
    assert_eq!(
        format_due_short(&due("2026-12-25"), "2026-12-22", Locale::Zh, Mdy),
        "12月25日"
    );
    assert_eq!(
        format_due_long(&due("2026-12-20"), "2026-12-22", Locale::Zh, Dmy),
        "已逾期 · 20日 12月"
    );
    assert_eq!(
        format_due_short(&due("2026-12-25"), "2026-12-22", Locale::En, Dmy),
        "25 Dec"
    );
    assert_eq!(
        format_due_short(&due("2027-12-25"), "2026-12-22", Locale::En, Ymd),
        "2027 Dec 25"
    );
    assert_eq!(
        format_due_short(&due("2026-12-22"), "2026-12-22", Locale::En, Ymd),
        "Today"
    );
}

// web test: "循环规则的结束日期跟随日期字段顺序"
#[test]
fn recurrence_end_date_follows_date_order() {
    use DateFieldOrder::{Dmy, Ymd};

    let rule = RecurrenceRule {
        freq: RecurrenceFreq::Yearly,
        interval: 1,
        weekdays: None,
        anchor_day: None,
        end_date: Some("2027-01-01".to_string()),
        max_occurrences: None,
    };
    assert_eq!(
        describe_recurrence(Some(&rule), Locale::En, Some(Ymd)),
        "Yearly · until 2027 Jan 1"
    );
    assert_eq!(
        describe_recurrence(Some(&rule), Locale::En, Some(Dmy)),
        "Yearly · until 1 Jan 2027"
    );
    assert_eq!(
        describe_recurrence(Some(&rule), Locale::Zh, Some(Ymd)),
        "每年 · 至 2027年1月1日"
    );
    assert_eq!(
        describe_recurrence(Some(&rule), Locale::Zh, Some(Dmy)),
        "每年 · 至 1日 1月 2027"
    );
}

// web test: "今天视图的分组标题跟随界面语言与日期顺序"
#[test]
fn today_group_label_follows_locale_and_date_order() {
    use DateFieldOrder::{Dmy, Mdy};

    let today = "2026-12-22";
    let data = create_initial_data(today, Locale::Zh);
    let zh_view = derive_workspace_view(&WorkspaceViewInput {
        data: &data,
        active_nav: crate::logic::workspace_data::NavId::Today,
        active_list_id: None,
        active_tab: TabId::All,
        sort_by: SortKey::Due,
        group_by: crate::logic::workspace_data::GroupBy::Time,
        completed_sort_by: SortKey::Completed,
        view_mode: ViewMode::List,
        today,
        locale: Locale::Zh,
        date_order: Some(Mdy),
    });
    assert_eq!(zh_view.view_label, "今天");
    assert_eq!(zh_view.groups[0].label, "12月22日 星期二");

    let english_view = derive_workspace_view(&WorkspaceViewInput {
        data: &data,
        active_nav: crate::logic::workspace_data::NavId::Today,
        active_list_id: None,
        active_tab: TabId::All,
        sort_by: SortKey::Due,
        group_by: crate::logic::workspace_data::GroupBy::Time,
        completed_sort_by: SortKey::Completed,
        view_mode: ViewMode::List,
        today,
        locale: Locale::En,
        date_order: Some(Dmy),
    });
    assert_eq!(english_view.view_label, "Today");
    assert_eq!(english_view.groups[0].label, "Tue, 22 Dec");
}
