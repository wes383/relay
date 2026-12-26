use crate::logic::date_key::local_timestamp_ms;
use crate::logic::i18n::Locale;
use crate::logic::workspace_data::{
    AppData, GroupBy, ListIconKey, ListMeta, NavId, SortKey, TabId, Task, TaskPriority, ViewMode,
};
use crate::logic::workspace_view::{WorkspaceView, WorkspaceViewInput, derive_workspace_view};
use chrono::NaiveDate;

pub const TODAY: &str = "2026-12-22";

pub fn ts(month: u32, day: u32, hour: u32, minute: u32) -> i64 {
    local_timestamp_ms(
        NaiveDate::from_ymd_opt(2026, month, day).expect("valid date"),
        hour,
        minute,
    )
}

pub fn make_task(id: &str) -> Task {
    Task {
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
        created_at: ts(12, 1, 9, 0),
    }
}

pub fn task(id: &str, configure: impl FnOnce(&mut Task)) -> Task {
    let mut task = make_task(id);
    configure(&mut task);
    task
}

pub fn lists() -> Vec<ListMeta> {
    vec![
        ListMeta {
            id: "work".to_string(),
            name: "工作".to_string(),
            icon: ListIconKey::Briefcase,
        },
        ListMeta {
            id: "life".to_string(),
            name: "生活".to_string(),
            icon: ListIconKey::Coffee,
        },
    ]
}

pub fn full_data() -> AppData {
    AppData {
        lists: lists(),
        tasks: vec![
            task("overdue-1", |task| {
                task.title = "逾期任务".to_string();
                task.list_id = "work".to_string();
                task.due_date = Some("2026-12-20".to_string());
                task.priority = TaskPriority::P1;
                task.created_at = ts(12, 1, 9, 0);
            }),
            task("today-1", |task| {
                task.title = "今天工作".to_string();
                task.list_id = "work".to_string();
                task.due_date = Some(TODAY.to_string());
                task.priority = TaskPriority::P2;
                task.created_at = ts(12, 1, 9, 5);
            }),
            task("today-2", |task| {
                task.title = "今天生活".to_string();
                task.list_id = "life".to_string();
                task.due_date = Some(TODAY.to_string());
                task.priority = TaskPriority::P1;
                task.created_at = ts(12, 1, 9, 10);
            }),
            task("upcoming-1", |task| {
                task.title = "接下来任务".to_string();
                task.list_id = "life".to_string();
                task.due_date = Some("2026-12-25".to_string());
                task.priority = TaskPriority::P3;
            }),
            task("unscheduled-1", |task| {
                task.title = "未安排任务".to_string();
                task.list_id = "work".to_string();
                task.priority = TaskPriority::P4;
            }),
            task("done-1", |task| {
                task.title = "已完成-读书".to_string();
                task.list_id = "life".to_string();
                task.due_date = Some("2026-12-21".to_string());
                task.priority = TaskPriority::P3;
                task.done = true;
                task.completed_at = Some(ts(12, 20, 10, 0));
            }),
            task("done-2", |task| {
                task.title = "已完成-周报".to_string();
                task.list_id = "work".to_string();
                task.due_date = Some("2026-12-19".to_string());
                task.priority = TaskPriority::P1;
                task.done = true;
                task.completed_at = Some(ts(12, 21, 10, 0));
            }),
        ],
    }
}

pub fn base_input<'a>(data: &'a AppData, today: &'a str) -> WorkspaceViewInput<'a> {
    WorkspaceViewInput {
        data,
        active_nav: NavId::MyTasks,
        active_list_id: None,
        active_tab: TabId::All,
        sort_by: SortKey::Due,
        group_by: GroupBy::Time,
        completed_sort_by: SortKey::Completed,
        view_mode: ViewMode::List,
        today,
        locale: Locale::Zh,
        date_order: None,
    }
}

pub fn view_with<'a>(
    data: &'a AppData,
    today: &'a str,
    configure: impl FnOnce(&mut WorkspaceViewInput<'a>),
) -> WorkspaceView<'a> {
    let mut input = base_input(data, today);
    configure(&mut input);
    derive_workspace_view(&input)
}

pub fn ids<T: std::borrow::Borrow<Task>>(tasks: &[T]) -> Vec<&str> {
    tasks
        .iter()
        .map(|task| {
            let task: &Task = task.borrow();
            task.id.as_str()
        })
        .collect()
}

pub fn group_ids<'a>(
    groups: &'a [crate::logic::workspace_view::TaskGroupView<'_>],
) -> Vec<&'a str> {
    groups.iter().map(|group| group.id.as_str()).collect()
}
