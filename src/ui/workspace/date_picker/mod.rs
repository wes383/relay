//! Shared calendar/date-time picker widgets used by dialogs and the inspector.

mod calendar;
mod field;
mod panel;
mod style;
mod time_panel;
mod time_picker;
mod time_picker_panel;

pub use field::{date_field_trigger, date_picker_popup};
pub use panel::{DatePickerPanelProps, date_picker_panel};
pub use time_panel::{DateTimePanelProps, date_time_panel};
pub use time_picker::{
    INSPECTOR_COMPLETED_TIME_IDS, INSPECTOR_DUE_TIME_IDS, TASK_DIALOG_DUE_TIME_IDS, TimeInputProps,
    TimePickerIds, time_input, time_picker_scroll_offsets,
};

use crate::logic::i18n::Locale;

pub(super) const CALENDAR_WIDTH: f32 = 212.0;
pub(super) const CALENDAR_HEIGHT: f32 = 295.0;
pub(super) const GRID_WIDTH: f32 = 196.0;
pub(super) const DAY_CELL: f32 = 28.0;
pub(super) const WEEKDAY_HEIGHT: f32 = 19.0;
pub(super) const CAPTION_HEIGHT: f32 = 28.0;
pub(super) const CAPTION_GAP: f32 = 16.0;
pub(super) const WEEK_GAP: f32 = 8.0;

pub(super) fn quick_column_width(locale: Locale, show_clear: bool) -> f32 {
    match (locale, show_clear) {
        (Locale::Zh, false) => 60.0,
        (Locale::Zh, true) => 72.0,
        (Locale::En, false) => 76.0,
        (Locale::En, true) => 88.0,
    }
}

fn date_picker_panel_width(locale: Locale, has_quick: bool, show_clear: bool) -> f32 {
    let quick = if has_quick {
        quick_column_width(locale, show_clear)
    } else {
        0.0
    };
    CALENDAR_WIDTH + quick
}

/// Width of the inspector's combined date + time panel (quick column, no clear button).
pub fn date_time_panel_width(locale: Locale) -> f32 {
    date_picker_panel_width(locale, true, false)
}
