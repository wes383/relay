//! Time picker auto-scroll commands when opening a picker popover.

use iced::Task;
use iced::widget::operation;
use iced::widget::scrollable::AbsoluteOffset;

use super::Message;
use crate::logic::time_format::TimeFormatPreference;
use crate::ui::workspace::date_picker::{TimePickerIds, time_picker_scroll_offsets};

pub(super) fn scroll_task(
    ids: TimePickerIds,
    value: &str,
    format: TimeFormatPreference,
) -> Task<Message> {
    let (hour, minute, period) = time_picker_scroll_offsets(value, format);
    let target = |id: &'static str, y: f32| -> Task<Message> {
        operation::scroll_to(
            iced::widget::Id::new(id),
            AbsoluteOffset {
                x: Some(0.0),
                y: Some(y),
            },
        )
    };
    let mut tasks = vec![target(ids.hour, hour), target(ids.minute, minute)];
    if format == TimeFormatPreference::H12 {
        tasks.push(target(ids.period, period));
    }
    Task::batch(tasks)
}
