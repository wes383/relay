use crate::app::RelayApp;
use crate::logic::reminder::{filter_reminder_minutes_input, parse_custom_reminder_minutes};
use crate::logic::task_mutations::set_task_reminder_in_place;

impl RelayApp {
    pub(in crate::app) fn select_inspector_reminder(&mut self, lead_minutes: Option<u32>) {
        let Some(task_id) = self.selected_task_id.clone() else {
            return;
        };
        let changed = set_task_reminder_in_place(&mut self.data, &task_id, lead_minutes);
        self.apply_inspector_change(changed);
        self.inspector.popover = None;
    }

    pub(in crate::app) fn change_inspector_reminder_custom(&mut self, value: String) {
        self.inspector.reminder_custom_input = filter_reminder_minutes_input(&value);
    }

    pub(in crate::app) fn save_inspector_reminder_custom(&mut self) {
        let Some(minutes) = parse_custom_reminder_minutes(&self.inspector.reminder_custom_input)
        else {
            return;
        };
        self.select_inspector_reminder(Some(minutes));
    }
}
