//! Recurrence popover: presets, custom cadence, weekdays, and stop conditions.

use iced::alignment::Vertical;
use iced::font::Weight;
use iced::widget::{column, container, row, space, text};
use iced::{Element, Length, Padding};

use super::editor_controls::compact_input;
use super::recurrence_end_picker::recurrence_end_picker;
use super::style::{option_button, primary_button, segmented_button};
use crate::app::{Message, RelayApp};
use crate::logic::recurrence::{
    RecurrencePresetId, RecurrenceStopMode, get_recurrence_preset_options,
    get_recurrence_stop_options, get_recurrence_units, get_weekday_picker_options,
};
use crate::strings::messages;
use crate::theme::{self, Palette};
use crate::ui::icons::{Icon, icon};

pub(super) fn recurrence_editor<'a>(app: &'a RelayApp, p: &Palette) -> Element<'a, Message> {
    let m = messages(app.settings.locale);
    let Some(draft) = app.inspector().recurrence.as_ref() else {
        return column![].into();
    };
    let locale = app.settings.locale;
    let due_date = app
        .inspector_display_task()
        .and_then(|task| task.due_date.as_deref())
        .filter(|value| !value.is_empty());

    let preset_rows: Vec<Element<'a, Message>> = get_recurrence_preset_options(locale)
        .into_iter()
        .map(|option| {
            let selected = draft.preset == option.id;
            let mut parts: Vec<Element<'a, Message>> = vec![
                container(
                    text(option.label)
                        .size(12.0)
                        .font(theme::font(Weight::Normal))
                        .color(p.ink.c900),
                )
                .width(Length::Fill)
                .into(),
            ];
            if selected {
                parts.push(icon(Icon::Check, 14.0, p.ink.c950));
            }
            option_button(
                row(parts)
                    .spacing(8.0)
                    .width(Length::Fill)
                    .align_y(Vertical::Center),
                false,
                Message::InspectorRecurrencePreset(option.id),
                p,
            )
        })
        .collect();
    let mut sections: Vec<Element<'a, Message>> =
        vec![column(preset_rows).spacing(2.0).width(Length::Fill).into()];

    if draft.preset != RecurrencePresetId::None {
        let mut fields: Vec<Element<'a, Message>> = Vec::new();
        if draft.is_custom() {
            fields.push(custom_cadence(draft, app, p));
        }
        if draft.is_weekly() {
            fields.push(weekday_picker(draft, app, p));
        }
        fields.push(stop_section(draft, due_date, app, p));
        if draft.stop_mode == RecurrenceStopMode::Date {
            fields.push(recurrence_end_picker(draft, due_date, app, p));
        } else if draft.stop_mode == RecurrenceStopMode::Count {
            fields.push(count_field(draft, app, p));
        }
        let can_save = draft.can_save(due_date);
        sections.push(
            container(column(fields).spacing(8.0).width(Length::Fill))
                .padding(Padding {
                    top: 8.0,
                    bottom: 0.0,
                    left: 6.0,
                    right: 6.0,
                })
                .width(Length::Fill)
                .into(),
        );
        // The popover content already has a 6 px horizontal inset; 2 px here
        // matches the 8 px bottom and right footer inset of the other menus.
        sections.push(
            container(
                row![
                    space().width(Length::Fill),
                    primary_button(m.common.save, can_save, Message::InspectorRecurrenceSave, p),
                ]
                .width(Length::Fill)
                .align_y(Vertical::Center),
            )
            .width(Length::Fill)
            .padding(Padding {
                top: 8.0,
                bottom: 2.0,
                left: 0.0,
                right: 2.0,
            })
            .into(),
        );
    }

    column(sections).spacing(0.0).width(Length::Fill).into()
}

fn section_label<'a>(label: &'a str, p: &Palette) -> Element<'a, Message> {
    text(label)
        .size(11.0)
        .font(theme::font(Weight::Normal))
        .color(p.ink.c700)
        .into()
}

fn custom_cadence<'a>(
    draft: &'a crate::app::RecurrenceDraft,
    app: &'a RelayApp,
    p: &Palette,
) -> Element<'a, Message> {
    let m = messages(app.settings.locale);
    let locale = app.settings.locale;
    let unit_buttons: Vec<Element<'a, Message>> = get_recurrence_units(locale)
        .into_iter()
        .map(|unit| {
            segmented_button(
                unit.label,
                draft.custom_freq == unit.id,
                30.0,
                11.5,
                Message::InspectorRecurrenceFreq(unit.id),
                p,
            )
        })
        .collect();
    let interval = row![
        text(m.recurrence_controls.every)
            .size(11.5)
            .font(theme::font(Weight::Normal))
            .color(p.ink.c700),
        container(compact_input(
            "",
            &draft.custom_interval,
            Message::InspectorRecurrenceInterval,
            None,
            None,
            Length::Fill,
            p,
        ))
        .width(Length::Fixed(72.0)),
    ]
    .spacing(8.0)
    .align_y(Vertical::Center);
    let unit_row = row(unit_buttons).spacing(6.0).width(Length::Fill);
    if locale == crate::logic::i18n::Locale::Zh {
        row![interval, unit_row]
            .spacing(8.0)
            .align_y(Vertical::Center)
            .width(Length::Fill)
            .into()
    } else {
        column![interval, unit_row]
            .spacing(8.0)
            .width(Length::Fill)
            .into()
    }
}

fn weekday_picker<'a>(
    draft: &'a crate::app::RecurrenceDraft,
    app: &'a RelayApp,
    p: &Palette,
) -> Element<'a, Message> {
    let m = messages(app.settings.locale);
    let buttons: Vec<Element<'a, Message>> = get_weekday_picker_options(app.settings.locale)
        .into_iter()
        .map(|option| {
            segmented_button(
                option.short_label,
                draft.weekdays.contains(&option.value),
                30.0,
                11.0,
                Message::InspectorRecurrenceWeekday(option.value),
                p,
            )
        })
        .collect();
    column![
        section_label(m.inspector.select_days, p),
        row(buttons).spacing(3.0).width(Length::Fill),
    ]
    .spacing(4.0)
    .width(Length::Fill)
    .into()
}

fn stop_section<'a>(
    draft: &'a crate::app::RecurrenceDraft,
    _due_date: Option<&str>,
    app: &'a RelayApp,
    p: &Palette,
) -> Element<'a, Message> {
    let m = messages(app.settings.locale);
    let buttons: Vec<Element<'a, Message>> = get_recurrence_stop_options(app.settings.locale)
        .into_iter()
        .map(|option| {
            segmented_button(
                option.label,
                draft.stop_mode == option.id,
                30.0,
                11.0,
                Message::InspectorRecurrenceStop(option.id),
                p,
            )
        })
        .collect();
    column![
        section_label(m.inspector.stop_condition, p),
        row(buttons).spacing(4.0).width(Length::Fill),
    ]
    .spacing(4.0)
    .width(Length::Fill)
    .into()
}

fn count_field<'a>(
    draft: &'a crate::app::RecurrenceDraft,
    app: &'a RelayApp,
    p: &Palette,
) -> Element<'a, Message> {
    let m = messages(app.settings.locale);
    row![
        text(m.recurrence_controls.count_before)
            .size(11.5)
            .font(theme::font(Weight::Normal))
            .color(p.ink.c700),
        container(compact_input(
            "",
            &draft.max_occurrences,
            Message::InspectorRecurrenceCount,
            None,
            None,
            Length::Fill,
            p,
        ))
        .width(Length::Fixed(64.0)),
        text(m.recurrence_controls.count_after)
            .size(11.5)
            .font(theme::font(Weight::Normal))
            .color(p.ink.c700),
    ]
    .spacing(6.0)
    .align_y(Vertical::Center)
    .width(Length::Fill)
    .into()
}
