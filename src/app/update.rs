use super::{Message, RelayApp};
use iced::Task;

mod batch;
mod calendar_board;
mod context_menu;
mod inspector_due;
mod inspector_edit;
mod inspector_fields;
mod keyboard_menu;
mod navigation_lists;
mod palette;
mod persistence;
mod platform;
mod quick_add;
mod quick_capture;
mod reminders;
mod settings_mobile;
mod shell_chrome;
mod task_dialog;
mod transfer;

impl RelayApp {
    pub fn update(&mut self, message: Message) -> Task<Message> {
        // Mouse presses repeat the same non-keyboard modality message; skip the
        // full update + animation sync when it would not change any state.
        match message {
            Message::InputModalityChanged(keyboard)
                if self.keyboard_modality == keyboard
                    && (keyboard || self.sidebar_focus.is_none()) =>
            {
                return Task::none();
            }
            _ => {}
        }
        let now = self.boot_config.clock.now_instant();
        let was_sheet_open = self.task_sheet_open();
        let previous_task = if was_sheet_open {
            self.selected_task_id.clone()
        } else {
            None
        };
        let task = self.update_inner(message);
        self.prune_batch_selection();
        self.process_reminders(false);
        self.sync_tray_tooltip(false);
        self.refresh_command_palette_results();
        self.sync_animations(now, previous_task.as_deref(), was_sheet_open);
        let frame_ticks_active = self.toasts.is_animating(now) || self.animations.is_animating();
        super::frames::set_enabled(frame_ticks_active);
        task
    }

    fn update_inner(&mut self, message: Message) -> Task<Message> {
        if !self.gate_allows(&message) {
            return Task::none();
        }
        if shell_chrome::handles(&message) {
            return self.shell_chrome_message(message);
        }
        if super::window_chrome::handles(&message) {
            return self.window_chrome_message(message);
        }
        if batch::handles(&message) {
            return self.batch_message(message);
        }
        if platform::handles(&message) {
            return self.platform_message(message);
        }
        if transfer::handles(&message) {
            return self.transfer_message(message);
        }
        if persistence::handles(&message) {
            return self.persistence_message(message);
        }
        if keyboard_menu::handles(&message) {
            return self.keyboard_menu_message(message);
        }
        if palette::handles(&message) {
            return self.palette_message(message);
        }
        if quick_add::handles(&message) {
            return self.quick_add_message(message);
        }
        if quick_capture::handles(&message) {
            return self.quick_capture_message(message);
        }
        if settings_mobile::handles(&message) {
            return self.settings_mobile_message(message);
        }
        if context_menu::handles(&message) {
            return self.context_menu_message(message);
        }
        if navigation_lists::handles(&message) {
            return self.navigation_lists_message(message);
        }
        if calendar_board::handles(&message) {
            return self.calendar_board_message(message);
        }
        if inspector_edit::handles(&message) {
            return self.inspector_edit_message(message);
        }
        if task_dialog::handles(&message) {
            return self.task_dialog_message(message);
        }
        if inspector_fields::handles(&message) {
            return self.inspector_fields_message(message);
        }
        if inspector_due::handles(&message) {
            return self.inspector_due_message(message);
        }
        if reminders::handles(&message) {
            return self.reminders_message(message);
        }

        match message {
            Message::RecoveryBackupRestored(result) | Message::RecoveryFreshStarted(result) => {
                self.handle_recovery_restored(result)
            }
            Message::RefreshToday | Message::TodayTimer => self.refresh_today(),
            _ => unreachable!("message routed to matching variant group"),
        }
    }
}
