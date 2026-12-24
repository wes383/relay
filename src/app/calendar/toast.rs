//! Toast labels for calendar drag-and-drop rescheduling.

use super::super::RelayApp;
use crate::logic::calendar::{CalendarDropTarget, CalendarDropTime};
use crate::logic::date_format::{DateWithWeekdayOptions, format_date_with_weekday};
use crate::strings::messages;

pub(super) fn calendar_toast_label(app: &RelayApp, target: &CalendarDropTarget) -> String {
    let m = messages(app.settings.locale);
    let locale = app.settings.locale;
    let date_order = app.settings.date_format;
    match target {
        CalendarDropTarget::Date { date_key, time } => {
            let date = format_date_with_weekday(
                date_key,
                locale,
                date_order,
                DateWithWeekdayOptions::default(),
            );
            match time {
                CalendarDropTime::Keep => date,
                CalendarDropTime::AllDay => (m.calendar.all_day_date)(&date),
                CalendarDropTime::At(value) => format!("{date} {value}"),
            }
        }
        CalendarDropTarget::Unscheduled => m.calendar.unscheduled.to_owned(),
    }
}
