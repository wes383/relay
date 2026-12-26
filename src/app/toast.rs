//! Toast queue, task completion toggling, undo, and expiry pruning.

use std::time::{Duration, Instant};

use super::{Message, RelayApp};
use crate::logic::animation::{TOAST_EXIT_DURATION, TOAST_MOTION_DURATION};
use crate::logic::date_format::{DateMonthStyle, format_date_with_optional_year};
use crate::logic::date_key::to_date_key_local;
use crate::logic::task_mutations::{
    TaskGroupDropChange, TaskToggleChange, toggle_task_in_place, undo_task_group_drop_in_place,
    undo_task_toggle_in_place,
};
use crate::logic::workspace_data::AppData;
use crate::strings::messages;
use crate::ui::overlay::{TOAST_DURATION_MS, ToastEntry};

#[derive(Clone)]
enum ToastUndo {
    Toggle(TaskToggleChange),
    GroupDrop(TaskGroupDropChange),
    Snapshot(AppData),
}

#[derive(Default)]
pub(super) struct ToastQueue {
    entries: Vec<ToastEntry<Message>>,
    deadlines: Vec<(u64, Instant)>,
    undos: Vec<(u64, ToastUndo)>,
    next_id: u64,
}

impl ToastQueue {
    pub(super) fn entries(&self) -> &[ToastEntry<Message>] {
        &self.entries
    }

    /// True while any visible toast is still entering or exiting.
    pub(super) fn is_animating(&self, now: Instant) -> bool {
        self.entries.iter().any(|entry| {
            if let Some(dismissed_at) = entry.dismissed_at {
                now.saturating_duration_since(dismissed_at) < TOAST_EXIT_DURATION
            } else {
                now.saturating_duration_since(entry.entered_at) < TOAST_MOTION_DURATION
            }
        })
    }

    /// True while a live (not yet dismissed) toast still needs its auto-expire
    /// deadline checked by a low-frequency timer.
    pub(super) fn has_pending_expiry(&self) -> bool {
        !self.deadlines.is_empty()
    }

    fn allocate_id(&mut self) -> u64 {
        self.next_id += 1;
        self.next_id
    }

    fn push(&mut self, entry: ToastEntry<Message>, undo: Option<ToastUndo>) {
        let id = entry.id;
        self.deadlines.push((
            id,
            Instant::now() + Duration::from_millis(TOAST_DURATION_MS),
        ));
        if let Some(outcome) = undo {
            self.undos.push((id, outcome));
        }
        self.entries.push(entry);
    }

    fn remove(&mut self, id: u64) {
        let now = Instant::now();
        if let Some(entry) = self.entries.iter_mut().find(|toast| toast.id == id) {
            entry.dismissed_at.get_or_insert(now);
        }
        self.deadlines.retain(|(toast_id, _)| *toast_id != id);
        self.undos.retain(|(toast_id, _)| *toast_id != id);
    }

    fn take_undo(&mut self, id: u64) -> Option<ToastUndo> {
        let index = self
            .undos
            .iter()
            .position(|(toast_id, _)| *toast_id == id)?;
        Some(self.undos.remove(index).1)
    }

    pub(super) fn prune(&mut self) {
        let now = Instant::now();
        let expired: Vec<u64> = self
            .deadlines
            .iter()
            .filter(|(_, deadline)| *deadline <= now)
            .map(|(id, _)| *id)
            .collect();
        for id in expired {
            self.remove(id);
        }
        self.entries.retain(|entry| {
            entry.dismissed_at.is_none_or(|dismissed| {
                now.saturating_duration_since(dismissed) < TOAST_EXIT_DURATION
            })
        });
    }
}

impl RelayApp {
    /// Toggles completion and pushes the undoable status toast.
    pub(super) fn toggle_task(&mut self, task_id: &str) {
        let now = self.now_millis();
        let Some(outcome) = toggle_task_in_place(&mut self.data, task_id, now) else {
            return;
        };
        self.mark_dirty();

        let locale = self.settings.locale;
        let m = messages(locale);
        let title = if outcome.completed
            && let Some(next_due) = outcome.next_due_date.as_deref()
        {
            let completed_on = outcome
                .completed_at
                .map(to_date_key_local)
                .unwrap_or_else(|| self.today.clone());
            let label = format_date_with_optional_year(
                next_due,
                &completed_on,
                locale,
                self.settings.date_format,
                DateMonthStyle::Short,
            );
            (m.toast.completed_next)(&label)
        } else if outcome.completed && outcome.recurrence_ended {
            m.toast.completed_recurrence_ended.to_string()
        } else if outcome.completed {
            m.toast.completed.to_string()
        } else {
            m.toast.marked_incomplete.to_string()
        };

        let id = self.toasts.allocate_id();
        let entry = ToastEntry::new(id, title, Message::ToastDismiss(id))
            .description(outcome.task_title.clone())
            .action(m.toast.undo.to_string(), Message::ToastUndo(id));
        self.toasts.push(entry, Some(ToastUndo::Toggle(outcome)));
    }

    pub(super) fn push_group_drop_toast(&mut self, outcome: TaskGroupDropChange, label: &str) {
        let m = messages(self.settings.locale);
        let title = if outcome.updated_priority {
            (m.toast.priority_changed)(label)
        } else if outcome.updated_list {
            (m.toast.moved_to_list)(label)
        } else {
            (m.toast.moved_to)(label)
        };
        let id = self.toasts.allocate_id();
        let entry = ToastEntry::new(id, title, Message::ToastDismiss(id))
            .description(outcome.task_title.clone())
            .action(m.toast.undo.to_string(), Message::ToastUndo(id));
        self.toasts.push(entry, Some(ToastUndo::GroupDrop(outcome)));
    }

    /// Plain informational toast without an action button.
    pub(super) fn push_toast(&mut self, title: impl Into<String>, description: Option<String>) {
        let id = self.toasts.allocate_id();
        let mut entry = ToastEntry::new(id, title, Message::ToastDismiss(id));
        if let Some(description) = description {
            entry = entry.description(description);
        }
        self.toasts.push(entry, None);
    }

    /// Toast with an Undo action that restores a full data snapshot.
    pub(super) fn push_snapshot_undo_toast(&mut self, title: impl Into<String>, snapshot: AppData) {
        let m = messages(self.settings.locale);
        let id = self.toasts.allocate_id();
        let entry = ToastEntry::new(id, title, Message::ToastDismiss(id))
            .action(m.toast.undo.to_string(), Message::ToastUndo(id));
        self.toasts.push(entry, Some(ToastUndo::Snapshot(snapshot)));
    }

    pub(super) fn undo_toast(&mut self, id: u64) {
        let Some(undo) = self.toasts.take_undo(id) else {
            self.toasts.remove(id);
            return;
        };
        let now = self.now_millis();
        match undo {
            ToastUndo::Toggle(outcome) => {
                undo_task_toggle_in_place(&mut self.data, &outcome, now);
            }
            ToastUndo::GroupDrop(outcome) => {
                undo_task_group_drop_in_place(&mut self.data, &outcome);
            }
            ToastUndo::Snapshot(snapshot) => {
                self.data = snapshot;
            }
        }
        self.toasts.remove(id);
        self.mark_dirty();
    }

    pub(super) fn dismiss_toast(&mut self, id: u64) {
        self.toasts.remove(id);
    }
}
