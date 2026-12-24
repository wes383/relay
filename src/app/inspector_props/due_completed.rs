use crate::app::RelayApp;
use crate::logic::date_key::{format_date_key, parse_date_key};
use crate::logic::date_picker::{month_or_today, shift_month};
use crate::logic::task_mutations::{
    set_task_due_in_place, set_task_list_in_place, set_task_priority_in_place,
};
use crate::logic::time_format::normalize_time_input;
use crate::logic::workspace_data::TaskPriority;

impl RelayApp {
    pub(in crate::app) fn apply_inspector_change(&mut self, changed: bool) -> bool {
        if changed {
            self.mark_dirty();
        }
        changed
    }

    pub(in crate::app) fn select_inspector_list(&mut self, list_id: String) {
        let Some(task_id) = self.selected_task_id.clone() else {
            return;
        };
        let changed = set_task_list_in_place(&mut self.data, &task_id, &list_id);
        self.apply_inspector_change(changed);
        self.inspector.popover = None;
    }

    pub(in crate::app) fn select_inspector_priority(&mut self, priority: TaskPriority) {
        let Some(task_id) = self.selected_task_id.clone() else {
            return;
        };
        let changed = set_task_priority_in_place(&mut self.data, &task_id, priority);
        self.apply_inspector_change(changed);
        self.inspector.popover = None;
    }

    pub(in crate::app) fn save_inspector_due(&mut self) {
        let Some((date, time)) = self.inspector.due_values() else {
            return;
        };
        let Some(task_id) = self.selected_task_id.clone() else {
            return;
        };
        let changed = set_task_due_in_place(&mut self.data, &task_id, Some(&date), time.as_deref());
        if self.apply_inspector_change(changed) {
            self.inspector.popover = None;
        }
    }

    pub(in crate::app) fn apply_due_quick(&mut self, date: String) {
        let Some(parsed) = parse_date_key(date.trim()) else {
            return;
        };
        let normalized_date = format_date_key(parsed);
        let time_input = self.inspector.due_time_input.trim();
        let time = if time_input.is_empty() {
            None
        } else {
            let Some(normalized) = normalize_time_input(time_input) else {
                return;
            };
            Some(normalized)
        };
        let Some(task_id) = self.selected_task_id.clone() else {
            return;
        };
        let changed = set_task_due_in_place(
            &mut self.data,
            &task_id,
            Some(&normalized_date),
            time.as_deref(),
        );
        if self.apply_inspector_change(changed) {
            self.inspector.popover = None;
        }
    }

    pub(in crate::app) fn clear_inspector_due(&mut self) {
        let Some(task_id) = self.selected_task_id.clone() else {
            return;
        };
        let changed = set_task_due_in_place(&mut self.data, &task_id, None, None);
        if self.apply_inspector_change(changed) {
            self.inspector.popover = None;
        }
    }

    pub(in crate::app) fn set_inspector_due_date(&mut self, value: String) {
        let trimmed = value.trim();
        if parse_date_key(trimmed).is_some() {
            self.inspector.due_month = month_or_today(trimmed, &self.today);
        }
        if trimmed.is_empty() {
            self.inspector.due_time_input.clear();
        }
        self.inspector.due_date_input = value;
    }

    pub(in crate::app) fn shift_inspector_due_month(&mut self, delta: i32) {
        let base = month_or_today(&self.inspector.due_month, &self.today);
        self.inspector.due_month = shift_month(&base, delta);
    }

    pub(in crate::app) fn set_inspector_completed_date(&mut self, value: String) {
        let trimmed = value.trim();
        if parse_date_key(trimmed).is_some() {
            self.inspector.completed_month = month_or_today(trimmed, &self.today);
        }
        self.inspector.completed_date_input = value;
    }

    pub(in crate::app) fn shift_inspector_completed_month(&mut self, delta: i32) {
        let base = month_or_today(&self.inspector.completed_month, &self.today);
        self.inspector.completed_month = shift_month(&base, delta);
    }

    pub(in crate::app) fn toggle_inspector_recurrence_end_picker(&mut self) {
        let open = !self.inspector.recurrence_end_picker_open;
        self.inspector.recurrence_end_picker_open = open;
        if open {
            let end_date = self
                .inspector
                .recurrence
                .as_ref()
                .map(|draft| draft.end_date.clone())
                .unwrap_or_default();
            self.inspector.recurrence_end_month = month_or_today(&end_date, &self.today);
        }
    }

    pub(in crate::app) fn close_inspector_recurrence_end_picker(&mut self) {
        self.inspector.recurrence_end_picker_open = false;
    }

    pub(in crate::app) fn set_inspector_recurrence_end_date(&mut self, value: String) {
        let trimmed = value.trim();
        if parse_date_key(trimmed).is_some() {
            self.inspector.recurrence_end_month = month_or_today(trimmed, &self.today);
        }
        if let Some(draft) = self.inspector.recurrence.as_mut() {
            draft.end_date = value;
        }
        self.inspector.recurrence_end_picker_open = false;
    }

    pub(in crate::app) fn shift_inspector_recurrence_end_month(&mut self, delta: i32) {
        let base = month_or_today(&self.inspector.recurrence_end_month, &self.today);
        self.inspector.recurrence_end_month = shift_month(&base, delta);
    }
}
