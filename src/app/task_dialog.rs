//! Task create/edit dialog state, entry points, field handlers, and deletion.

use iced::widget::{Id, text_editor};

use super::{RecurrenceDraft, RelayApp};

use crate::logic::recurrence::{RecurrenceFreq, RecurrenceRule};
use crate::logic::reminder::ReminderChoice;

use crate::logic::workspace_data::{ListMeta, Task as DataTask, TaskDraft, TaskPriority};

mod handlers;

mod actions;

mod open;

mod recurrence;

mod reminder;

mod submit;

pub const TASK_DIALOG_TITLE_ID: &str = "task-dialog-title";

pub const TASK_DIALOG_DESCRIPTION_ID: &str = "task-dialog-description";

pub fn task_dialog_title_id() -> Id {
    Id::new(TASK_DIALOG_TITLE_ID)
}

pub fn task_dialog_description_id() -> Id {
    Id::new(TASK_DIALOG_DESCRIPTION_ID)
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum TaskDialogMode {
    Create,
    Edit,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum TaskDialogDropdown {
    List,
    Repeat,
    DueDate,
    DueTime,
    RepeatEndDate,
    Reminder,
}

pub struct TaskDialogState {
    pub mode: TaskDialogMode,
    pub task_id: Option<String>,
    pub title: String,
    pub description: text_editor::Content,
    pub list_id: String,
    pub due_date: String,
    pub due_time: String,
    pub due_picker_month: String,
    pub priority: TaskPriority,
    pub recurrence: RecurrenceDraft,
    pub repeat_end_picker_month: String,
    pub weekdays_touched: bool,
    pub initial_due_date: String,
    pub reminder_choice: ReminderChoice,
    pub reminder_custom_minutes: String,
    pub open_dropdown: Option<TaskDialogDropdown>,
    pub error: Option<&'static str>,
}

pub(in crate::app) struct TaskDialogSeed {
    pub title: String,
    pub list_id: Option<String>,
    pub due_date: Option<String>,
    pub due_time: Option<String>,
    pub reminder_lead_minutes: Option<u32>,
    pub priority: TaskPriority,
    pub recurrence: Option<RecurrenceRule>,
}

impl TaskDialogSeed {
    pub fn new(
        list_id: Option<String>,
        due_date: Option<String>,
        due_time: Option<String>,
        priority: TaskPriority,
    ) -> Self {
        Self {
            title: String::new(),
            list_id,
            due_date,
            due_time,
            reminder_lead_minutes: None,
            priority,
            recurrence: None,
        }
    }

    pub fn from_draft(draft: Option<TaskDraft>, default_list_id: &str) -> Self {
        match draft {
            Some(draft) => Self {
                title: draft.title,
                list_id: (!draft.list_id.is_empty()).then_some(draft.list_id),
                due_date: draft.due_date,
                due_time: draft.due_time,
                reminder_lead_minutes: draft.reminder_lead_minutes,
                priority: draft.priority,
                recurrence: draft.recurrence,
            },
            None => Self::new(
                (!default_list_id.is_empty()).then(|| default_list_id.to_owned()),
                None,
                None,
                TaskPriority::P4,
            ),
        }
    }
}

impl TaskDialogState {
    fn create(seed: TaskDialogSeed, lists: &[ListMeta], today: &str) -> Self {
        let list_id = seed
            .list_id
            .filter(|id| lists.iter().any(|list| &list.id == id))
            .or_else(|| lists.first().map(|list| list.id.clone()))
            .unwrap_or_default();
        let due_date = seed.due_date.unwrap_or_default();
        let due_ref = (!due_date.trim().is_empty()).then_some(due_date.as_str());
        let recurrence_rule = seed.recurrence;
        let recurrence = RecurrenceDraft::new(recurrence_rule.as_ref(), due_ref, today);
        let weekdays_touched = recurrence_rule.as_ref().is_some_and(|rule| {
            rule.freq == RecurrenceFreq::Weekly
                && rule.weekdays.as_ref().is_some_and(|days| !days.is_empty())
        });
        let due_time = seed.due_time.unwrap_or_default();
        let (reminder_choice, reminder_custom_minutes) =
            reminder_state(&due_date, &due_time, seed.reminder_lead_minutes);
        Self {
            mode: TaskDialogMode::Create,
            task_id: None,
            title: seed.title,
            description: text_editor::Content::default(),
            list_id,
            initial_due_date: due_date.clone(),
            due_date,
            due_time,
            due_picker_month: String::new(),
            priority: seed.priority,
            recurrence,
            repeat_end_picker_month: String::new(),
            weekdays_touched,
            reminder_choice,
            reminder_custom_minutes,
            open_dropdown: None,
            error: None,
        }
    }

    pub(super) fn edit(task: &DataTask, today: &str) -> Self {
        let due_date = task.due_date.clone().unwrap_or_default();
        let due_ref = (!due_date.trim().is_empty()).then_some(due_date.as_str());
        let recurrence = RecurrenceDraft::new(task.recurrence.as_ref(), due_ref, today);
        let weekdays_touched = task.recurrence.as_ref().is_some_and(|rule| {
            rule.freq == RecurrenceFreq::Weekly
                && rule.weekdays.as_ref().is_some_and(|days| !days.is_empty())
        });
        let due_time = task.due_time.clone().unwrap_or_default();
        let (reminder_choice, reminder_custom_minutes) =
            reminder_state(&due_date, &due_time, task.reminder_lead_minutes);
        Self {
            mode: TaskDialogMode::Edit,
            task_id: Some(task.id.clone()),
            title: task.title.clone(),
            description: text_editor::Content::with_text(&task.description),
            list_id: task.list_id.clone(),
            initial_due_date: due_date.clone(),
            due_date,
            due_time,
            due_picker_month: String::new(),
            priority: task.priority,
            recurrence,
            repeat_end_picker_month: String::new(),
            weekdays_touched,
            reminder_choice,
            reminder_custom_minutes,
            open_dropdown: None,
            error: None,
        }
    }
}

fn reminder_state(due_date: &str, due_time: &str, lead: Option<u32>) -> (ReminderChoice, String) {
    if due_date.trim().is_empty() || due_time.trim().is_empty() {
        return (ReminderChoice::None, String::new());
    }
    let choice = ReminderChoice::for_lead(lead);
    let custom = if choice == ReminderChoice::Custom {
        lead.map(|minutes| minutes.to_string()).unwrap_or_default()
    } else {
        String::new()
    };
    (choice, custom)
}
