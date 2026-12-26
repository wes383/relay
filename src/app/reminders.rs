//! Due-reminder scanning, toast dispatch, and notification-click navigation.

use std::path::PathBuf;
use std::time::Duration as StdDuration;

use chrono::{Local, TimeZone};
use iced::Task;

use crate::logic::date_format::{DateMonthStyle, format_date_with_optional_year};
use crate::logic::limits::clamp_chars;
use crate::logic::reminder::{DueReminder, due_datetime_ms, take_due_reminders};
use crate::logic::time_format::format_time_from_date;
use crate::logic::workspace_data::NavId;
use crate::notifications::{self, ReminderNotification};
use crate::strings::messages;

use super::{Message, RelayApp};

impl RelayApp {
    /// Reminder poll cadence, or `None` when no reminder is pending.
    pub(in crate::app) fn reminder_tick_interval(&self) -> Option<StdDuration> {
        if !self.bootstrapped || self.recovery.is_some() || self.close_flush_failed.is_some() {
            return None;
        }
        crate::logic::reminder::reminder_poll_interval_ms(&self.data, self.now_millis())
            .map(StdDuration::from_millis)
    }

    /// Scans pending reminders, marks due ones as handled, and shows Windows
    /// toasts for those still inside the grace window. `force` bypasses the
    /// data-epoch guard (used by `Message::ReminderTimer`); otherwise the scan
    /// only runs after workspace data changed.
    pub(in crate::app) fn process_reminders(&mut self, force: bool) {
        if !self.bootstrapped || self.recovery.is_some() || self.close_flush_failed.is_some() {
            return;
        }
        if !force && self.last_reminder_scan_epoch == self.data_epoch {
            return;
        }
        self.last_reminder_scan_epoch = self.data_epoch;
        let now_ms = self.now_millis();
        let (reminders, changed) = take_due_reminders(&mut self.data, now_ms);
        if changed {
            self.mark_dirty();
            self.last_reminder_scan_epoch = self.data_epoch;
        }
        if reminders.is_empty() || !self.notifications_enabled() {
            return;
        }
        let icon_path = self.notification_icon_path();
        for reminder in &reminders {
            let notification = self.build_reminder_notification(reminder, now_ms);
            notifications::show_reminder(notification, icon_path.clone());
        }
    }

    /// System toasts are disabled in unit tests and in-memory (non-persisted)
    /// sessions such as the screenshot harness.
    fn notifications_enabled(&self) -> bool {
        self.boot_config.persist && !cfg!(test)
    }

    fn notification_icon_path(&self) -> Option<PathBuf> {
        notifications::ensure_notification_icon(self.boot_config.storage_path.as_deref())
    }

    pub(super) fn build_reminder_notification(
        &self,
        reminder: &DueReminder,
        now_ms: i64,
    ) -> ReminderNotification {
        let locale = self.settings.locale;
        let m = messages(locale);
        let status = if now_ms < reminder.due_ms {
            let minutes_left = ((reminder.due_ms - now_ms + 59_999) / 60_000).max(1);
            (m.reminder.due_in)(u32::try_from(minutes_left).unwrap_or(u32::MAX))
        } else {
            m.reminder.due_now.to_string()
        };
        let date_label = format_date_with_optional_year(
            &reminder.due_date,
            &self.today,
            locale,
            self.settings.date_format,
            DateMonthStyle::Short,
        );
        let time_label = due_datetime_ms(&reminder.due_date, &reminder.due_time)
            .and_then(|ms| Local.timestamp_millis_opt(ms).single())
            .map(|datetime| format_time_from_date(datetime, locale, self.settings.time_format))
            .unwrap_or_else(|| reminder.due_time.clone());
        ReminderNotification {
            task_id: reminder.task_id.clone(),
            title: clamp_chars(&reminder.title, 120),
            status,
            due: format!("{date_label} {time_label}"),
        }
    }

    /// Opens the task behind a clicked notification: dismisses blocking overlays,
    /// navigates to the task's list (or Completed when done), selects the task so
    /// its inspector is visible, and brings the main window to the foreground.
    pub(in crate::app) fn open_task_from_notification(&mut self, task_id: &str) -> Task<Message> {
        let Some((list_id, done)) = self
            .data
            .tasks
            .iter()
            .find(|task| task.id == task_id)
            .map(|task| (task.list_id.clone(), task.done))
        else {
            return self.focus_main_window();
        };
        self.close_command_palette();
        self.platform.return_to_tray = false;
        let _ = self.close_quick_add();
        self.close_task_dialog();
        self.close_list_dialog();
        self.pending_delete_task = None;
        self.pending_delete_list = None;
        self.pending_confirm_delete_task = false;
        self.pending_confirm_delete_list = false;
        self.close_context_menu();
        self.inspector.popover = None;
        self.inspector.menu_open = false;
        self.settings_open = false;
        self.settings_menu = None;
        self.mobile_nav_open = false;
        self.toolbar_menu = None;
        self.list_menu_open = None;
        self.cancel_board_drag();
        self.cancel_calendar_drag();
        self.calendar_day = None;
        self.calendar_unscheduled_open = false;
        self.calendar_hovered_task = None;

        if done {
            self.select_nav(NavId::Completed);
        } else if self.data.lists.iter().any(|list| list.id == list_id) {
            self.select_list(&list_id);
        } else {
            self.select_nav(NavId::MyTasks);
        }
        self.select_task(task_id);
        self.platform.window_hidden = false;
        self.focus_main_window()
    }
}
