//! Completion timestamp editor shown inside the inspector popover.

use iced::alignment::Vertical;
use iced::widget::{column, container, row, space};
use iced::{Element, Length};

use super::style::{POPOVER_FOOTER_PADDING, divider, primary_button, subtle_button};
use crate::app::{Message, RelayApp};
use crate::logic::date_key::add_days;
use crate::logic::quick_date_options::QuickDateOption;
use crate::strings::messages;
use crate::theme::Palette;
use crate::ui::workspace::date_picker::{
    DateTimePanelProps, INSPECTOR_COMPLETED_TIME_IDS, date_time_panel,
};

pub(super) fn completed_editor<'a>(app: &'a RelayApp, p: &Palette) -> Element<'a, Message> {
    let m = messages(app.settings.locale);
    let state = app.inspector();
    let quick_dates = [
        QuickDateOption {
            label: m.date_picker.quick_today.to_string(),
            value: app.today.clone(),
        },
        QuickDateOption {
            label: m.date_picker.quick_yesterday.to_string(),
            value: add_days(&app.today, -1),
        },
        QuickDateOption {
            label: m.date_picker.quick_two_days_ago.to_string(),
            value: add_days(&app.today, -2),
        },
    ];
    let panel = date_time_panel(
        DateTimePanelProps {
            date: &state.completed_date_input,
            time: &state.completed_time_input,
            today: &app.today,
            view_month: &state.completed_month,
            min_date: None,
            locale: app.settings.locale,
            week_start: app.settings.week_start,
            quick_dates: &quick_dates,
            allow_clear_time: false,
            time_format: app.settings.time_format,
            time_ids: INSPECTOR_COMPLETED_TIME_IDS,
            time_open: state.completed_time_picker_open,
            time_label: m.date_picker.time,
            clear_time_label: m.date_picker.clear_time,
            on_date: Message::InspectorCompletedDateChanged,
            on_quick: None,
            on_time: Message::InspectorCompletedTimeChanged,
            on_time_toggle: Message::InspectorCompletedTimePickerToggle,
            on_time_close: Message::InspectorCompletedTimePickerClose,
            on_prev_month: Message::InspectorCompletedMonthShift(-1),
            on_next_month: Message::InspectorCompletedMonthShift(1),
        },
        p,
    );
    let footer = row![
        subtle_button(m.inspector.set_now, Message::InspectorCompletedSetNow, p),
        space().width(Length::Fill),
        primary_button(
            m.common.save,
            state.completed_values().is_some(),
            Message::InspectorCompletedSave,
            p,
        ),
    ]
    .align_y(Vertical::Center)
    .width(Length::Fill);
    column![
        panel,
        divider(p.line_subtle),
        container(footer)
            .width(Length::Fill)
            .padding(POPOVER_FOOTER_PADDING),
    ]
    .width(Length::Fill)
    .into()
}
