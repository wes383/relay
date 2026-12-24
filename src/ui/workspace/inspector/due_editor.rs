//! Due-date/time editor shown inside the inspector popover.

use iced::alignment::Vertical;
use iced::widget::{column, container, row, space};
use iced::{Element, Length};

use super::style::{POPOVER_FOOTER_PADDING, divider, primary_button, subtle_button};
use crate::app::{Message, RelayApp};
use crate::logic::date_key::parse_date_key;
use crate::logic::quick_date_options::get_quick_date_options;
use crate::strings::messages;
use crate::theme::Palette;
use crate::ui::workspace::date_picker::{
    DateTimePanelProps, INSPECTOR_DUE_TIME_IDS, date_time_panel,
};

pub(super) fn due_editor<'a>(app: &'a RelayApp, p: &Palette) -> Element<'a, Message> {
    let m = messages(app.settings.locale);
    let state = app.inspector();
    let quick_dates =
        get_quick_date_options(&app.today, app.settings.locale, app.settings.week_start);
    let panel = date_time_panel(
        DateTimePanelProps {
            date: &state.due_date_input,
            time: &state.due_time_input,
            today: &app.today,
            view_month: &state.due_month,
            min_date: None,
            locale: app.settings.locale,
            week_start: app.settings.week_start,
            quick_dates: &quick_dates,
            allow_clear_time: true,
            time_format: app.settings.time_format,
            time_ids: INSPECTOR_DUE_TIME_IDS,
            time_open: state.due_time_picker_open,
            time_label: m.date_picker.time,
            clear_time_label: m.date_picker.clear_time,
            on_date: Message::InspectorDueDateChanged,
            on_quick: Some(Message::InspectorDueQuick),
            on_time: Message::InspectorDueTimeChanged,
            on_time_toggle: Message::InspectorDueTimePickerToggle,
            on_time_close: Message::InspectorDueTimePickerClose,
            on_prev_month: Message::InspectorDueMonthShift(-1),
            on_next_month: Message::InspectorDueMonthShift(1),
        },
        p,
    );
    let has_date = parse_date_key(state.due_date_input.trim()).is_some();
    let clear_left: Element<'a, Message> = if has_date {
        subtle_button(m.inspector.clear_date, Message::InspectorDueClear, p)
    } else {
        space().width(Length::Shrink).into()
    };
    let footer = row![
        clear_left,
        space().width(Length::Fill),
        primary_button(
            m.common.save,
            state.due_values().is_some(),
            Message::InspectorDueSave,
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
