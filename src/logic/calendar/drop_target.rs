//! Calendar drag target resolution and conversion to task due updates.

use super::timeline::{TIMELINE_HEIGHT, timeline_time_from_y};
use crate::logic::workspace_data::Task;
use crate::logic::workspace_view::TaskGroupDropUpdate;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum CalendarCellKind {
    Month,
    AllDay,
    Timed,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum CalendarDropTime {
    /// Preserve the task's existing due time (month cell).
    Keep,
    /// Clear the due time (all-day lane).
    AllDay,
    /// Snap to a specific `HH:MM` (timeline column).
    At(String),
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum CalendarDropTarget {
    Date {
        date_key: String,
        time: CalendarDropTime,
    },
    Unscheduled,
}

/// Resolves a hovered date cell to a target, or `None` when nothing changes.
pub fn resolve_calendar_date_drop(
    task: &Task,
    date_key: &str,
    kind: CalendarCellKind,
    local_y: f32,
) -> Option<CalendarDropTarget> {
    let time = match kind {
        CalendarCellKind::Month => CalendarDropTime::Keep,
        CalendarCellKind::AllDay => CalendarDropTime::AllDay,
        CalendarCellKind::Timed => {
            CalendarDropTime::At(timeline_time_from_y(local_y.clamp(0.0, TIMELINE_HEIGHT)))
        }
    };
    let date_changed = task.due_date.as_deref() != Some(date_key);
    let time_changed = match &time {
        CalendarDropTime::Keep => false,
        CalendarDropTime::AllDay => task.due_time.as_deref().is_some(),
        CalendarDropTime::At(next) => task.due_time.as_deref() != Some(next.as_str()),
    };
    (date_changed || time_changed).then(|| CalendarDropTarget::Date {
        date_key: date_key.to_owned(),
        time,
    })
}

pub fn resolve_calendar_unscheduled_drop(task: &Task) -> Option<CalendarDropTarget> {
    task.due_date
        .as_deref()
        .is_some_and(|date| !date.is_empty())
        .then_some(CalendarDropTarget::Unscheduled)
}

pub fn drop_calendar_task(target: &CalendarDropTarget) -> TaskGroupDropUpdate {
    match target {
        CalendarDropTarget::Date { date_key, time } => TaskGroupDropUpdate {
            due_date: Some(Some(date_key.clone())),
            due_time: match time {
                CalendarDropTime::Keep => None,
                CalendarDropTime::AllDay => Some(None),
                CalendarDropTime::At(value) => Some(Some(value.clone())),
            },
            list_id: None,
            priority: None,
        },
        CalendarDropTarget::Unscheduled => TaskGroupDropUpdate {
            due_date: Some(None),
            due_time: None,
            list_id: None,
            priority: None,
        },
    }
}
