use crate::logic::date_format::DateFieldOrder;
use crate::logic::i18n::Locale;
use crate::logic::task_row::derive_task_row_time;
use crate::logic::time_format::TimeFormatPreference;
use crate::logic::workspace_data::{
    AppData, GroupBy, ListIconKey, ListMeta, NavId, SortKey, TabId, Task, TaskPriority, ViewMode,
};
use crate::logic::workspace_view::{WorkspaceView, WorkspaceViewInput, derive_workspace_view};

const TODAY: &str = "2026-12-22";

fn task(id: &str, due_date: Option<&str>, due_time: Option<&str>) -> Task {
    Task {
        id: id.to_string(),
        title: id.to_string(),
        description: String::new(),
        list_id: "work".to_string(),
        due_date: due_date.map(str::to_string),
        due_time: due_time.map(str::to_string),
        reminder_lead_minutes: None,
        reminder_fired_key: None,
        priority: TaskPriority::P2,
        subtasks: Vec::new(),
        recurrence: None,
        recurrence_index: None,
        series_id: None,
        done: false,
        completed_at: None,
        created_at: crate::logic::date_key::local_timestamp_ms(
            chrono::NaiveDate::from_ymd_opt(2026, 12, 1).expect("date"),
            9,
            5,
        ),
    }
}

fn data_with(tasks: Vec<Task>) -> AppData {
    AppData {
        lists: vec![ListMeta {
            id: "work".to_string(),
            name: "Work".to_string(),
            icon: ListIconKey::Briefcase,
        }],
        tasks,
    }
}

fn view_for<'a>(data: &'a AppData, nav: NavId, sort_by: SortKey) -> WorkspaceView<'a> {
    derive_workspace_view(&WorkspaceViewInput {
        data,
        active_nav: nav,
        active_list_id: None,
        active_tab: TabId::All,
        sort_by,
        group_by: GroupBy::Time,
        completed_sort_by: SortKey::Completed,
        view_mode: ViewMode::List,
        today: TODAY,
        locale: Locale::En,
        date_order: Some(DateFieldOrder::Ymd),
    })
}

#[test]
fn overdue_due_row_shows_prominent_overdue_label() {
    let data = data_with(vec![task("overdue", Some("2026-12-20"), None)]);
    let view = view_for(&data, NavId::MyTasks, SortKey::Due);
    let row = derive_task_row_time(
        &data.tasks[0],
        &view,
        TODAY,
        Locale::En,
        DateFieldOrder::Ymd,
        TimeFormatPreference::H24,
    );
    assert!(row.show);
    assert_eq!(row.label, "Dec 20");
    assert!(row.prominent);
}

#[test]
fn today_due_row_shows_only_due_time_for_on_time_tasks() {
    let data = data_with(vec![
        task("today-timed", Some(TODAY), Some("18:00")),
        task("today-untimed", Some(TODAY), None),
    ]);
    let view = view_for(&data, NavId::Today, SortKey::Due);
    let timed = derive_task_row_time(
        &data.tasks[0],
        &view,
        TODAY,
        Locale::En,
        DateFieldOrder::Ymd,
        TimeFormatPreference::H24,
    );
    assert!(timed.show);
    assert_eq!(timed.label, "18:00");
    assert!(!timed.prominent);

    let untimed = derive_task_row_time(
        &data.tasks[1],
        &view,
        TODAY,
        Locale::En,
        DateFieldOrder::Ymd,
        TimeFormatPreference::H24,
    );
    assert!(!untimed.show);
    assert!(untimed.label.is_empty());
}

#[test]
fn today_due_overdue_row_combines_date_and_time() {
    let data = data_with(vec![task("overdue", Some("2026-12-20"), Some("18:00"))]);
    let view = view_for(&data, NavId::Today, SortKey::Due);
    let row = derive_task_row_time(
        &data.tasks[0],
        &view,
        TODAY,
        Locale::En,
        DateFieldOrder::Ymd,
        TimeFormatPreference::H24,
    );
    assert!(row.show);
    assert_eq!(row.label, "Dec 20 18:00");
    assert!(row.prominent);
}

#[test]
fn title_sort_hides_time_column_and_created_sort_uses_created_timestamp() {
    let data = data_with(vec![task("today", Some(TODAY), None)]);
    let title_view = view_for(&data, NavId::MyTasks, SortKey::Title);
    let row = derive_task_row_time(
        &data.tasks[0],
        &title_view,
        TODAY,
        Locale::En,
        DateFieldOrder::Ymd,
        TimeFormatPreference::H24,
    );
    assert!(!row.show);
    assert!(!row.prominent);

    let created_view = view_for(&data, NavId::MyTasks, SortKey::Created);
    let row = derive_task_row_time(
        &data.tasks[0],
        &created_view,
        TODAY,
        Locale::En,
        DateFieldOrder::Ymd,
        TimeFormatPreference::H24,
    );
    assert!(row.show);
    assert!(!row.prominent);
    assert!(row.label.contains("Dec 1"), "label was {row:?}");
}
