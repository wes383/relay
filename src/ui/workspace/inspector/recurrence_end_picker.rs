//! End-date calendar picker rendered under the recurrence stop condition.

use iced::font::Weight;
use iced::widget::{column, text};
use iced::{Element, Length};

use super::super::date_picker::{
    DatePickerPanelProps, date_field_trigger, date_picker_panel, date_picker_popup,
};
use crate::app::{Message, RecurrenceDraft, RelayApp};
use crate::logic::date_key::parse_date_key;
use crate::logic::date_picker::{format_picker_date_label, month_or_today};
use crate::strings::messages;
use crate::theme::{self, Palette};

pub(super) fn recurrence_end_picker<'a>(
    draft: &'a RecurrenceDraft,
    due_date: Option<&'a str>,
    app: &'a RelayApp,
    p: &Palette,
) -> Element<'a, Message> {
    let m = messages(app.settings.locale);
    let locale = app.settings.locale;
    let state = app.inspector();
    let open = state.recurrence_end_picker_open;
    let label = format_picker_date_label(
        &draft.end_date,
        &app.today,
        locale,
        app.settings.date_format,
    );
    let trigger = date_field_trigger(
        &label,
        m.recurrence_controls.select_end_date_placeholder,
        open,
        Message::InspectorRecurrenceEndPickerToggle,
        p,
    );
    let month = month_or_today(&state.recurrence_end_month, &app.today);
    let min_date = due_date
        .filter(|value| parse_date_key(value).is_some())
        .unwrap_or(&app.today);
    let picker = date_picker_popup(
        trigger,
        move |popup_p: &Palette| {
            date_picker_panel(
                DatePickerPanelProps {
                    date: &draft.end_date,
                    today: &app.today,
                    view_month: &month,
                    min_date: Some(min_date),
                    locale,
                    week_start: app.settings.week_start,
                    quick_dates: &[],
                    show_clear: false,
                    clear_label: "",
                    on_date: Message::InspectorRecurrenceEndDate,
                    on_quick: None,
                    on_clear: None,
                    on_prev_month: Message::InspectorRecurrenceEndMonthShift(-1),
                    on_next_month: Message::InspectorRecurrenceEndMonthShift(1),
                },
                popup_p,
            )
        },
        open,
        Message::InspectorRecurrenceEndPickerClose,
        p,
    );
    let mut items: Vec<Element<'a, Message>> = vec![
        picker,
        text(m.recurrence_controls.end_date_hint)
            .size(10.5)
            .font(theme::font(Weight::Normal))
            .color(p.ink.c700)
            .into(),
    ];
    if draft.end_date_invalid(due_date) {
        items.push(
            text(m.inspector.end_date_error)
                .size(10.5)
                .font(theme::font(Weight::Normal))
                .color(p.destructive)
                .into(),
        );
    }
    column(items).spacing(4.0).width(Length::Fill).into()
}
