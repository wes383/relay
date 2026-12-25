use crate::app::{Message, RelayApp};
use iced::Task;

pub(super) fn handles(message: &Message) -> bool {
    matches!(
        message,
        Message::CalendarShift(..)
            | Message::CalendarToday
            | Message::CalendarModeSelected(..)
            | Message::CalendarOpenDay(..)
            | Message::CalendarCreateAt(..)
            | Message::CalendarDayPanelOpen(..)
            | Message::CalendarDayPanelClose
            | Message::CalendarUnscheduledToggle
            | Message::CalendarUnscheduledClose
            | Message::CalendarTaskHover(..)
            | Message::CalendarTaskHoverExit(..)
            | Message::CalendarTaskPressed(..)
            | Message::CalendarHover(..)
            | Message::CalendarHoverExit(..)
            | Message::CalendarNowTick
            | Message::BoardCardPressed(..)
            | Message::BoardGroupEnter(..)
            | Message::BoardGroupExit(..)
    )
}

impl RelayApp {
    pub(super) fn calendar_board_message(&mut self, message: Message) -> Task<Message> {
        match message {
            Message::CalendarShift(delta) => self.calendar_shift(delta),
            Message::CalendarToday => self.calendar_today(),
            Message::CalendarModeSelected(mode) => self.select_calendar_mode(mode),
            Message::CalendarOpenDay(date_key) => self.open_calendar_day(&date_key),
            Message::CalendarCreateAt(date_key, due_time) => {
                self.calendar_create_at(&date_key, due_time)
            }
            Message::CalendarDayPanelOpen(date_key) => {
                self.open_calendar_day_panel(&date_key);
                Task::none()
            }
            Message::CalendarDayPanelClose => {
                self.close_calendar_day_panel();
                Task::none()
            }
            Message::CalendarUnscheduledToggle => {
                self.toggle_calendar_unscheduled();
                self.scroll_timeline_to_focus()
            }
            Message::CalendarUnscheduledClose => {
                self.calendar_unscheduled_open = false;
                Task::none()
            }
            Message::CalendarTaskHover(task_id) => {
                if self.calendar_drag.is_none() {
                    self.calendar_hovered_task = Some(task_id);
                }
                Task::none()
            }
            Message::CalendarTaskHoverExit(task_id) => {
                if self.calendar_hovered_task.as_deref() == Some(task_id.as_str()) {
                    self.calendar_hovered_task = None;
                }
                Task::none()
            }
            Message::CalendarTaskPressed(task_id, cursor, local, width) => {
                self.begin_calendar_drag(&task_id, cursor, local, width);
                Task::none()
            }
            Message::CalendarHover(region, local_y) => {
                self.calendar_hover(region, local_y);
                Task::none()
            }
            Message::CalendarHoverExit(region) => {
                self.calendar_hover_exit(region);
                Task::none()
            }
            Message::CalendarNowTick => {
                self.handle_now_tick();
                Task::none()
            }
            Message::BoardCardPressed(task_id, cursor, local) => {
                self.begin_board_drag(&task_id, cursor, local);
                Task::none()
            }
            Message::BoardGroupEnter(group_id) => {
                self.board_group_enter(&group_id);
                Task::none()
            }
            Message::BoardGroupExit(group_id) => {
                self.board_group_exit(&group_id);
                Task::none()
            }
            _ => unreachable!("message routed to matching variant group"),
        }
    }
}
