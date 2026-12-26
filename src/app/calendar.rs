//! Calendar navigation, day panel, unscheduled popover, and drag rescheduling.

use iced::widget::operation;
use iced::widget::scrollable::AbsoluteOffset;
use iced::{Point, Task};

mod toast;

use super::task_dialog::TaskDialogSeed;
use super::{Message, RelayApp};
use crate::logic::calendar::{
    CalendarCellKind, CalendarDropTarget, CalendarMode, drop_calendar_task, focus_minutes_scoped,
    resolve_calendar_date_drop, resolve_calendar_unscheduled_drop, shift_anchor, timeline_days,
    timeline_scroll_top,
};
use crate::logic::drag::{Point2, exceeds_drag_threshold};
use crate::logic::task_mutations::apply_task_group_drop_in_place;
use crate::logic::workspace_data::{TaskPriority, ViewMode};
use crate::logic::workspace_view::{effective_view_mode_for, in_nav_scope, is_today_view};

pub(crate) const CALENDAR_TIMELINE_ID: &str = "calendar-timeline";

/// Regions that can receive a dragged calendar task.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum CalendarHoverRegion {
    MonthCell(String),
    AllDayCell(String),
    TimedColumn(String),
    Unscheduled,
}

#[derive(Debug, Clone)]
pub(super) struct CalendarDrag {
    pub(super) task_id: String,
    start_cursor: Point,
    pub(super) cursor: Point,
    pub(super) offset: Point,
    pub(super) source_width: f32,
    pub(super) dragging: bool,
    hover_region: Option<CalendarHoverRegion>,
    pub(super) drop_target: Option<CalendarDropTarget>,
}

impl RelayApp {
    pub fn active_calendar_mode(&self, day_only: bool) -> CalendarMode {
        if day_only {
            CalendarMode::Day
        } else {
            self.calendar_mode
        }
    }

    pub fn effective_calendar_anchor(&self, day_only: bool) -> &str {
        if day_only {
            &self.today
        } else {
            &self.calendar_anchor
        }
    }

    pub(super) fn scroll_timeline_to_focus(&self) -> Task<Message> {
        let list_id = self.active_list_id.as_deref();
        if effective_view_mode_for(self.active_nav, list_id, self.view_mode) != ViewMode::Calendar {
            return Task::none();
        }
        let day_only = is_today_view(self.active_nav, list_id);
        let mode = self.active_calendar_mode(day_only);
        if mode == CalendarMode::Month {
            return Task::none();
        }
        let anchor = self.effective_calendar_anchor(day_only).to_owned();
        let days = timeline_days(&anchor, mode, self.settings.week_start);
        let focus = focus_minutes_scoped(
            &self.data.tasks,
            |task| in_nav_scope(task, self.active_nav, list_id, &self.today),
            &days,
            &self.today,
            Some(self.calendar_now_minutes),
        );
        let top = timeline_scroll_top(focus);
        operation::scroll_to(
            CALENDAR_TIMELINE_ID,
            AbsoluteOffset {
                x: Some(0.0),
                y: Some(top),
            },
        )
    }

    pub(super) fn calendar_shift(&mut self, delta: i32) -> Task<Message> {
        if crate::logic::workspace_view::is_today_view(
            self.active_nav,
            self.active_list_id.as_deref(),
        ) {
            return Task::none();
        }
        self.calendar_unscheduled_open = false;
        self.cancel_calendar_drag();
        let mode = self.active_calendar_mode(false);
        self.calendar_anchor =
            shift_anchor(&self.calendar_anchor, mode, delta, self.settings.week_start);
        self.scroll_timeline_to_focus()
    }

    pub(super) fn calendar_today(&mut self) -> Task<Message> {
        self.calendar_unscheduled_open = false;
        self.cancel_calendar_drag();
        self.calendar_anchor = self.today.clone();
        self.scroll_timeline_to_focus()
    }

    pub(super) fn select_calendar_mode(&mut self, mode: CalendarMode) -> Task<Message> {
        self.calendar_unscheduled_open = false;
        self.cancel_calendar_drag();
        self.calendar_mode = mode;
        self.scroll_timeline_to_focus()
    }

    pub(super) fn open_calendar_day(&mut self, date_key: &str) -> Task<Message> {
        self.calendar_unscheduled_open = false;
        self.cancel_calendar_drag();
        self.calendar_anchor = date_key.to_owned();
        self.calendar_mode = CalendarMode::Day;
        self.scroll_timeline_to_focus()
    }

    pub(super) fn calendar_create_at(
        &mut self,
        date_key: &str,
        due_time: Option<String>,
    ) -> Task<Message> {
        if self.modal_open() {
            return Task::none();
        }
        self.calendar_unscheduled_open = false;
        let seed = TaskDialogSeed::new(
            self.active_list_id.clone(),
            Some(date_key.to_owned()),
            due_time,
            TaskPriority::P4,
        );
        self.open_create_task_dialog(seed)
    }

    pub(super) fn open_calendar_day_panel(&mut self, date_key: &str) {
        self.prepare_task_switch();
        self.task_sheet_open = !crate::logic::layout::inspector_docked(self.tier());
        self.selected_task_id = None;
        self.inspector_closing = false;
        self.toolbar_menu = None;
        self.inspector.menu_open = false;
        self.calendar_unscheduled_open = false;
        self.calendar_day = Some(date_key.to_owned());
    }

    pub(super) fn close_calendar_day_panel(&mut self) {
        self.toolbar_menu = None;
        self.inspector.menu_open = false;
        self.calendar_unscheduled_open = false;
        if crate::logic::layout::inspector_docked(self.tier()) {
            if !self.inspector_closing {
                self.inspector_closing = true;
                self.mark_dirty();
            }
            return;
        }
        // Keep the date until the side-sheet slide-out finishes so the panel
        // content stays painted while closing; `sync_animations` clears it.
        if self.calendar_day.is_some() {
            self.task_sheet_open = false;
        }
    }

    pub(super) fn toggle_calendar_unscheduled(&mut self) {
        self.calendar_unscheduled_open = !self.calendar_unscheduled_open;
        self.toolbar_menu = None;
        self.list_menu_open = None;
    }

    pub(super) fn handle_now_tick(&mut self) {
        self.calendar_now_minutes = self.minutes_now();
    }

    // ---- calendar drag -------------------------------------------------

    pub(super) fn begin_calendar_drag(
        &mut self,
        task_id: &str,
        cursor: Point,
        offset: Point,
        source_width: f32,
    ) {
        if self.any_drag_session_active() {
            return;
        }
        let list_id = self.active_list_id.as_deref();
        if effective_view_mode_for(self.active_nav, list_id, self.view_mode) != ViewMode::Calendar
            || !self.data.tasks.iter().any(|task| {
                task.id == task_id && in_nav_scope(task, self.active_nav, list_id, &self.today)
            })
        {
            return;
        }
        self.toolbar_menu = None;
        self.list_menu_open = None;
        self.calendar_unscheduled_open = false;
        self.calendar_hovered_task = None;
        self.calendar_drag = Some(CalendarDrag {
            task_id: task_id.to_owned(),
            start_cursor: cursor,
            cursor,
            offset,
            source_width,
            dragging: false,
            hover_region: None,
            drop_target: None,
        });
    }

    pub(super) fn update_calendar_drag(&mut self, position: Point) {
        let Some(drag) = self.calendar_drag.as_mut() else {
            return;
        };
        drag.cursor = position;
        if !drag.dragging
            && exceeds_drag_threshold(
                Point2::new(drag.start_cursor.x, drag.start_cursor.y),
                Point2::new(position.x, position.y),
            )
        {
            drag.dragging = true;
        }
    }

    pub(super) fn calendar_hover(&mut self, region: CalendarHoverRegion, local_y: f32) {
        let Some(task_id) = self.calendar_drag.as_ref().map(|drag| drag.task_id.clone()) else {
            return;
        };
        let Some(task) = self.data.tasks.iter().find(|task| task.id == task_id) else {
            return;
        };
        let target = match &region {
            CalendarHoverRegion::MonthCell(date) => {
                resolve_calendar_date_drop(task, date, CalendarCellKind::Month, 0.0)
            }
            CalendarHoverRegion::AllDayCell(date) => {
                resolve_calendar_date_drop(task, date, CalendarCellKind::AllDay, 0.0)
            }
            CalendarHoverRegion::TimedColumn(date) => {
                resolve_calendar_date_drop(task, date, CalendarCellKind::Timed, local_y)
            }
            CalendarHoverRegion::Unscheduled => resolve_calendar_unscheduled_drop(task),
        };
        if let Some(drag) = self.calendar_drag.as_mut() {
            drag.hover_region = Some(region);
            drag.drop_target = target;
        }
    }

    pub(super) fn calendar_hover_exit(&mut self, region: CalendarHoverRegion) {
        let Some(drag) = self.calendar_drag.as_mut() else {
            return;
        };
        if drag.hover_region.as_ref() == Some(&region) {
            drag.hover_region = None;
            drag.drop_target = None;
        }
    }

    pub(super) fn finish_calendar_drag(&mut self) {
        let Some(drag) = self.calendar_drag.take() else {
            return;
        };
        if !drag.dragging {
            self.select_task(&drag.task_id);
            return;
        }
        let Some(target) = drag.drop_target else {
            return;
        };
        let update = drop_calendar_task(&target);
        let label = toast::calendar_toast_label(self, &target);
        let Some(outcome) = apply_task_group_drop_in_place(&mut self.data, &drag.task_id, &update)
        else {
            return;
        };
        self.calendar_unscheduled_open = false;
        self.mark_dirty();
        self.push_group_drop_toast(outcome, &label);
    }

    pub(super) fn cancel_calendar_drag(&mut self) {
        self.calendar_drag = None;
    }
}
