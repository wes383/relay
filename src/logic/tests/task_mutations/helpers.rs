use crate::logic::date_key::local_timestamp_ms;
use crate::logic::recurrence::{RecurrenceFreq, RecurrenceRule};
use crate::logic::workspace_data::{AppData, ListIconKey, ListMeta, Task, TaskPriority};
use chrono::NaiveDate;

pub fn ts(year: i32, month: u32, day: u32, hour: u32, minute: u32) -> i64 {
    local_timestamp_ms(
        NaiveDate::from_ymd_opt(year, month, day).expect("valid date"),
        hour,
        minute,
    )
}

pub fn today_ts(year: i32, month: u32, day: u32) -> i64 {
    ts(year, month, day, 10, 0)
}

pub fn make_task(id: &str, configure: impl FnOnce(&mut Task)) -> Task {
    let mut task = Task {
        id: id.to_string(),
        title: id.to_string(),
        description: String::new(),
        list_id: "work".to_string(),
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
        created_at: ts(2026, 12, 1, 9, 0),
    };
    configure(&mut task);
    task
}

pub fn make_data(tasks: Vec<Task>, lists: Vec<ListMeta>) -> AppData {
    AppData { lists, tasks }
}

pub fn daily(configure: impl FnOnce(&mut RecurrenceRule)) -> RecurrenceRule {
    let mut rule = RecurrenceRule::simple(RecurrenceFreq::Daily, 1);
    configure(&mut rule);
    rule
}

pub fn plain_daily() -> RecurrenceRule {
    daily(|_| {})
}

pub fn find_task<'a>(data: &'a AppData, id: &str) -> &'a Task {
    data.tasks
        .iter()
        .find(|task| task.id == id)
        .unwrap_or_else(|| panic!("task {id} should exist"))
}

pub fn list_meta(id: &str, name: &str, icon: ListIconKey) -> ListMeta {
    ListMeta {
        id: id.to_string(),
        name: name.to_string(),
        icon,
    }
}
