//! Derived workspace view state (from `workspace-view.ts`).

mod candidates;
mod derive;
mod flags;
mod groups;
mod tabs;

pub use candidates::{
    first_tab_candidate_task, get_list_candidate_tasks, get_nav_candidate_tasks,
    get_tab_candidate_tasks,
};
pub use derive::derive_workspace_view;
pub use flags::{
    effective_group_by_for, effective_view_mode_for, grouping_enabled_for, in_nav_scope,
    is_list_only, is_today_view, should_reset_active_tab_for,
};

use crate::logic::date_format::DateFieldOrder;
use crate::logic::i18n::Locale;
use crate::logic::workspace_data::{
    AppData, GroupBy, ListMeta, NavId, SortKey, TabId, Task, TaskPriority, ViewMode,
};

#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct TaskGroupDropUpdate {
    /// `None` means unset, `Some(None)` clears the date, `Some(Some(_))` sets it.
    pub due_date: Option<Option<String>>,
    pub due_time: Option<Option<String>>,
    pub list_id: Option<String>,
    pub priority: Option<TaskPriority>,
}

#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct TaskGroupAddDefaults {
    pub due_date: Option<Option<String>>,
    pub list_id: Option<String>,
    pub priority: Option<TaskPriority>,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum DropPolicy {
    OverdueBefore { today: String },
}

impl DropPolicy {
    pub fn accepts(&self, task: &Task) -> bool {
        match self {
            Self::OverdueBefore { today } => task
                .due_date
                .as_deref()
                .is_some_and(|due_date| !due_date.is_empty() && due_date < today.as_str()),
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct TaskGroupView<'a> {
    pub id: String,
    pub label: String,
    pub tasks: Vec<&'a Task>,
    pub allow_add: Option<bool>,
    pub collapsible: Option<bool>,
    pub add_defaults: Option<TaskGroupAddDefaults>,
    pub drop_update: Option<TaskGroupDropUpdate>,
    pub accept_drop: Option<DropPolicy>,
}

impl TaskGroupView<'_> {
    pub fn accepts_drop(&self, task: &Task) -> bool {
        self.accept_drop
            .as_ref()
            .is_none_or(|policy| policy.accepts(task))
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct TaskTabView {
    pub id: TabId,
    pub label: String,
    pub count: usize,
    pub active: bool,
}

#[derive(Debug, Clone, Copy)]
pub struct WorkspaceViewInput<'a> {
    pub data: &'a AppData,
    pub active_nav: NavId,
    pub active_list_id: Option<&'a str>,
    pub active_tab: TabId,
    pub sort_by: SortKey,
    pub group_by: GroupBy,
    pub completed_sort_by: SortKey,
    pub view_mode: ViewMode,
    pub today: &'a str,
    pub locale: Locale,
    pub date_order: Option<DateFieldOrder>,
}

/// Borrowed derived workspace view: task vectors and list lookup hold references
/// into `WorkspaceViewInput::data` and `active_list_id` instead of deep-copying tasks.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct WorkspaceView<'a> {
    pub lists_by_id: std::collections::HashMap<&'a str, &'a ListMeta>,
    pub scope_tasks: Vec<&'a Task>,
    pub view_label: String,
    pub is_completed_view: bool,
    pub is_today_view: bool,
    pub show_overdue_date: bool,
    pub list_only: bool,
    pub effective_view_mode: ViewMode,
    pub tabs_enabled: bool,
    pub active_sort_by: SortKey,
    pub scoped_overdue: Vec<&'a Task>,
    pub scoped_today: Vec<&'a Task>,
    pub scoped_upcoming: Vec<&'a Task>,
    pub scoped_unscheduled: Vec<&'a Task>,
    pub today_tab_active: TabId,
    pub visible_tab: TabId,
    pub tabs: Option<Vec<TaskTabView>>,
    pub default_list_for_add: Option<&'a str>,
    pub is_specific_list_view: bool,
    pub grouping_enabled: bool,
    pub effective_group_by: GroupBy,
    pub today_filtered_tasks: Vec<&'a Task>,
    pub tab_scoped_tasks: Vec<&'a Task>,
    pub flat_mode: bool,
    pub flat_tasks: Vec<&'a Task>,
    pub groups: Vec<TaskGroupView<'a>>,
    pub should_reset_active_tab: bool,
}

pub(super) fn all_label(locale: Locale) -> &'static str {
    match locale {
        Locale::Zh => "全部",
        Locale::En => "All",
    }
}

pub(super) fn tab_label(locale: Locale, tab: TabId) -> &'static str {
    match (locale, tab) {
        (Locale::Zh, TabId::All) => "全部",
        (Locale::Zh, TabId::Overdue) => "已逾期",
        (Locale::Zh, TabId::Today) => "今天",
        (Locale::Zh, TabId::Upcoming) => "接下来",
        (Locale::Zh, TabId::Unscheduled) => "未安排",
        (Locale::En, TabId::All) => "All",
        (Locale::En, TabId::Overdue) => "Overdue",
        (Locale::En, TabId::Today) => "Today",
        (Locale::En, TabId::Upcoming) => "Upcoming",
        (Locale::En, TabId::Unscheduled) => "Unscheduled",
    }
}
