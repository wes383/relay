//! Keyboard-roving row tables for context main menu and submenus.

use super::menu_scope::MenuRows;
use super::{ContextMenuAction, ContextMenuTarget, ContextSubmenuKind, Message, RelayApp};
use crate::logic::context_menu::reminder_menu_choices;
use crate::logic::reminder::{REMINDER_PRESETS, task_has_due_time};
use crate::logic::workspace_data::get_priority_options;
use crate::strings::messages;

impl RelayApp {
    pub(super) fn context_main_rows(&self) -> MenuRows {
        let Some(state) = &self.context_menu else {
            return MenuRows::empty();
        };
        let m = messages(self.settings.locale);
        match &state.target {
            ContextMenuTarget::Task(task_id) => {
                let task = self.data.tasks.iter().find(|task| &task.id == task_id);
                let (done_label, done_msg) = match task {
                    Some(task) if task.done => (
                        m.common.mark_incomplete,
                        ContextMenuAction::ToggleTask(task.id.clone()),
                    ),
                    _ => (
                        m.common.mark_complete,
                        ContextMenuAction::ToggleTask(task_id.clone()),
                    ),
                };
                let mut rows = MenuRows::empty();
                let entries = [
                    (
                        true,
                        done_label.to_owned(),
                        Some(Message::ContextMenuAction(done_msg)),
                    ),
                    (
                        true,
                        m.common.edit_task.to_owned(),
                        Some(Message::ContextMenuAction(ContextMenuAction::EditTask(
                            task_id.clone(),
                        ))),
                    ),
                    (false, String::new(), None),
                    (
                        true,
                        m.inspector.priority.to_owned(),
                        Some(Message::ContextMenuSubmenu(Some(
                            ContextSubmenuKind::Priority,
                        ))),
                    ),
                    (
                        true,
                        m.reminder.label.to_owned(),
                        Some(Message::ContextMenuSubmenu(Some(
                            ContextSubmenuKind::Reminder,
                        ))),
                    ),
                    (
                        true,
                        m.context_menu.move_to_list.to_owned(),
                        Some(Message::ContextMenuSubmenu(Some(
                            ContextSubmenuKind::MoveToList,
                        ))),
                    ),
                    (false, String::new(), None),
                    (
                        true,
                        m.common.delete_task.to_owned(),
                        Some(Message::ContextMenuAction(ContextMenuAction::DeleteTask(
                            task_id.clone(),
                        ))),
                    ),
                ];
                for (enabled, label, message) in entries {
                    rows.enabled.push(enabled);
                    rows.labels.push(label);
                    rows.messages.push(message);
                }
                rows
            }
            ContextMenuTarget::List(list_id) => {
                let can_delete = self.data.lists.len() > 1;
                let entries = [
                    (
                        true,
                        m.sidebar.rename_and_icon.to_owned(),
                        Some(Message::ContextMenuAction(ContextMenuAction::RenameList(
                            list_id.clone(),
                        ))),
                    ),
                    (
                        can_delete,
                        m.sidebar.delete_list.to_owned(),
                        can_delete.then(|| {
                            Message::ContextMenuAction(ContextMenuAction::DeleteList(
                                list_id.clone(),
                            ))
                        }),
                    ),
                ];
                let mut rows = MenuRows::empty();
                for (enabled, label, message) in entries {
                    rows.enabled.push(enabled);
                    rows.labels.push(label);
                    rows.messages.push(message);
                }
                rows
            }
            ContextMenuTarget::Batch => {
                let entries = [
                    (
                        m.inspector.priority.to_owned(),
                        ContextSubmenuKind::Priority,
                    ),
                    (m.reminder.label.to_owned(), ContextSubmenuKind::Reminder),
                    (
                        m.context_menu.move_to_list.to_owned(),
                        ContextSubmenuKind::MoveToList,
                    ),
                ];
                let mut rows = MenuRows::empty();
                for (label, kind) in entries {
                    rows.enabled.push(true);
                    rows.labels.push(label);
                    rows.messages
                        .push(Some(Message::ContextMenuSubmenu(Some(kind))));
                }
                rows
            }
        }
    }

    pub(super) fn context_submenu_rows(&self) -> MenuRows {
        let Some(state) = &self.context_menu else {
            return MenuRows::empty();
        };
        let m = messages(self.settings.locale);
        let mut rows = MenuRows::empty();
        // Index 0 is always the submenu header label (non-selectable).
        rows.enabled.push(false);
        rows.labels.push(String::new());
        rows.messages.push(None);
        if let ContextMenuTarget::Batch = state.target {
            match state.open_submenu {
                Some(ContextSubmenuKind::Priority) => {
                    for option in get_priority_options(self.settings.locale) {
                        rows.enabled.push(true);
                        rows.labels.push(option.label.to_owned());
                        rows.messages.push(Some(Message::ContextMenuAction(
                            ContextMenuAction::BatchSetPriority(option.id),
                        )));
                    }
                }
                Some(ContextSubmenuKind::Reminder) => {
                    let any_due = self
                        .data
                        .tasks
                        .iter()
                        .filter(|task| self.batch.selected.contains(&task.id))
                        .any(task_has_due_time);
                    if any_due {
                        for (lead, label) in reminder_menu_choices(self.settings.locale) {
                            rows.enabled.push(true);
                            rows.labels.push(label.to_owned());
                            rows.messages.push(Some(Message::ContextMenuAction(
                                ContextMenuAction::BatchSetReminder(lead),
                            )));
                        }
                    } else {
                        rows.enabled.push(false);
                        rows.labels.push(m.reminder.needs_time.to_owned());
                        rows.messages.push(None);
                    }
                }
                Some(ContextSubmenuKind::MoveToList) => {
                    if self.data.lists.is_empty() {
                        rows.enabled.push(false);
                        rows.labels.push(String::new());
                        rows.messages.push(None);
                    } else {
                        for list in &self.data.lists {
                            rows.enabled.push(true);
                            rows.labels.push(list.name.clone());
                            rows.messages.push(Some(Message::ContextMenuAction(
                                ContextMenuAction::BatchMoveToList(list.id.clone()),
                            )));
                        }
                    }
                }
                None => {}
            }
            return rows;
        }
        let ContextMenuTarget::Task(task_id) = &state.target else {
            return MenuRows::empty();
        };
        let task = self.data.tasks.iter().find(|task| &task.id == task_id);
        match state.open_submenu {
            Some(ContextSubmenuKind::Priority) => {
                for option in get_priority_options(self.settings.locale) {
                    let is_sel = task.is_some_and(|task| task.priority == option.id);
                    if is_sel {
                        rows.selected = Some(rows.enabled.len());
                    }
                    rows.enabled.push(true);
                    rows.labels.push(option.label.to_owned());
                    rows.messages.push(Some(Message::ContextMenuAction(
                        ContextMenuAction::SetPriority(task_id.clone(), option.id),
                    )));
                }
            }
            Some(ContextSubmenuKind::Reminder) => {
                let reminder_task = task.filter(|task| task_has_due_time(task));
                if let Some(task) = reminder_task {
                    let selected_lead = task.reminder_lead_minutes;
                    for (lead, label) in reminder_menu_choices(self.settings.locale) {
                        if selected_lead == lead {
                            rows.selected = Some(rows.enabled.len());
                        }
                        rows.enabled.push(true);
                        rows.labels.push(label.to_owned());
                        rows.messages.push(Some(Message::ContextMenuAction(
                            ContextMenuAction::SetReminder(task_id.clone(), lead),
                        )));
                    }
                    if let Some(lead) =
                        selected_lead.filter(|lead| !REMINDER_PRESETS.contains(lead))
                    {
                        rows.selected = Some(rows.enabled.len());
                        rows.enabled.push(true);
                        rows.labels.push((m.reminder.minutes_before)(lead));
                        rows.messages.push(Some(Message::ContextMenuAction(
                            ContextMenuAction::SetReminder(task_id.clone(), Some(lead)),
                        )));
                    }
                } else {
                    rows.enabled.push(false);
                    rows.labels.push(m.reminder.needs_time.to_owned());
                    rows.messages.push(None);
                }
            }
            Some(ContextSubmenuKind::MoveToList) => {
                if self.data.lists.is_empty() {
                    rows.enabled.push(false);
                    rows.labels.push(String::new());
                    rows.messages.push(None);
                } else {
                    for list in &self.data.lists {
                        let is_sel = task.is_some_and(|task| task.list_id == list.id);
                        if is_sel {
                            rows.selected = Some(rows.enabled.len());
                        }
                        rows.enabled.push(true);
                        rows.labels.push(list.name.clone());
                        rows.messages.push(Some(Message::ContextMenuAction(
                            ContextMenuAction::MoveToList(task_id.clone(), list.id.clone()),
                        )));
                    }
                }
            }
            None => {}
        }
        rows
    }
}
