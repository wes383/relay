//! Recurrence controls embedded in the task create/edit dialog.

use iced::alignment::Vertical;
use iced::font::Weight;
use iced::widget::{column, container, row, text};
use iced::{Element, Length};

use super::date_picker::{
    DatePickerPanelProps, date_field_trigger, date_picker_panel, date_picker_popup,
};
use super::task_dialog_fields::{compact_input, field_label, segmented_button};
use crate::app::{Message, RelayApp, TaskDialogDropdown, TaskDialogState};
use crate::logic::date_key::parse_date_key;
use crate::logic::date_picker::{format_picker_date_label, month_or_today};
use crate::logic::recurrence::{
    RecurrencePresetId, RecurrenceStopMode, get_recurrence_preset_options,
    get_recurrence_stop_options, get_recurrence_units, get_weekday_picker_options,
};
use crate::strings::messages;
use crate::theme::{self, Palette};
use crate::ui::overlay::{SelectConfig, SelectEvents, SelectOption, select};

const DIALOG_FIELD_WIDTH: f32 = 447.0;

pub(super) fn recurrence_section<'a>(
    app: &'a RelayApp,
    dialog: &'a TaskDialogState,
    p: &Palette,
) -> Element<'a, Message> {
    let m = messages(app.settings.locale);
    let locale = app.settings.locale;
    let draft = &dialog.recurrence;
    let preset_options: Vec<SelectOption<'a, RecurrencePresetId>> =
        get_recurrence_preset_options(locale)
            .into_iter()
            .map(|option| SelectOption::new(option.id, option.label))
            .collect();
    let repeat_select = select(
        m.dialogs.repeat_placeholder,
        preset_options,
        Some(&draft.preset),
        SelectConfig::new(
            dialog.open_dropdown == Some(TaskDialogDropdown::Repeat),
            SelectEvents {
                on_open: Message::TaskDialogRepeatToggle,
                on_dismiss: Message::TaskDialogDropdownClose,
            },
            Length::Fill,
            DIALOG_FIELD_WIDTH,
        )
        .highlighted(app.menu_highlight(crate::app::MenuScope::TaskDialogRepeat)),
        Message::TaskDialogRepeatPreset,
        p,
    );
    let mut fields: Vec<Element<'a, Message>> =
        vec![field_label(m.dialogs.repeat_label, false, p), repeat_select];

    if draft.preset != RecurrencePresetId::None {
        let due_date = (!dialog.due_date.trim().is_empty()).then_some(dialog.due_date.trim());
        if dialog.due_date.trim().is_empty() {
            fields.push(
                text(m.dialogs.repeat_no_due_hint)
                    .size(11.0)
                    .font(theme::font(Weight::Normal))
                    .color(p.ink.c600)
                    .into(),
            );
        }
        if draft.is_custom() {
            fields.push(custom_cadence(draft, locale, p));
        }
        if draft.is_weekly() {
            fields.push(
                text(m.inspector.select_days)
                    .size(11.0)
                    .font(theme::font(Weight::Normal))
                    .color(p.ink.c700)
                    .into(),
            );
            let buttons: Vec<Element<'a, Message>> = get_weekday_picker_options(locale)
                .into_iter()
                .map(|option| {
                    segmented_button(
                        option.short_label,
                        draft.weekdays.contains(&option.value),
                        30.0,
                        11.0,
                        Message::TaskDialogRepeatWeekday(option.value),
                        p,
                    )
                })
                .collect();
            fields.push(row(buttons).spacing(3.0).width(Length::Fill).into());
        }
        fields.push(
            text(m.inspector.stop_condition)
                .size(11.0)
                .font(theme::font(Weight::Normal))
                .color(p.ink.c700)
                .into(),
        );
        let stop_buttons: Vec<Element<'a, Message>> = get_recurrence_stop_options(locale)
            .into_iter()
            .map(|option| {
                segmented_button(
                    option.label,
                    draft.stop_mode == option.id,
                    30.0,
                    11.0,
                    Message::TaskDialogRepeatStop(option.id),
                    p,
                )
            })
            .collect();
        fields.push(row(stop_buttons).spacing(4.0).width(Length::Fill).into());
        if draft.stop_mode == RecurrenceStopMode::Date {
            let open = dialog.open_dropdown == Some(TaskDialogDropdown::RepeatEndDate);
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
                Message::TaskDialogRepeatEndPickerToggle,
                p,
            );
            let month = month_or_today(&dialog.repeat_end_picker_month, &app.today);
            let min_date = due_date
                .filter(|value| parse_date_key(value).is_some())
                .unwrap_or(&app.today);
            fields.push(date_picker_popup(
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
                            on_date: Message::TaskDialogRepeatEndDate,
                            on_quick: None,
                            on_clear: None,
                            on_prev_month: Message::TaskDialogRepeatEndMonthShift(-1),
                            on_next_month: Message::TaskDialogRepeatEndMonthShift(1),
                        },
                        popup_p,
                    )
                },
                open,
                Message::TaskDialogDropdownClose,
                p,
            ));
            fields.push(
                text(m.recurrence_controls.end_date_hint)
                    .size(10.5)
                    .font(theme::font(Weight::Normal))
                    .color(p.ink.c700)
                    .into(),
            );
            if draft.end_date_invalid(due_date) {
                fields.push(
                    text(m.inspector.end_date_error)
                        .size(10.5)
                        .font(theme::font(Weight::Normal))
                        .color(p.destructive)
                        .into(),
                );
            }
        } else if draft.stop_mode == RecurrenceStopMode::Count {
            fields.push(
                row![
                    text(m.recurrence_controls.count_before)
                        .size(11.5)
                        .font(theme::font(Weight::Normal))
                        .color(p.ink.c700),
                    container(compact_input(
                        "",
                        &draft.max_occurrences,
                        Message::TaskDialogRepeatCount,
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
                .into(),
            );
        }
    }

    column(fields).spacing(6.0).width(Length::Fill).into()
}

fn custom_cadence<'a>(
    draft: &'a crate::app::RecurrenceDraft,
    locale: crate::logic::i18n::Locale,
    p: &Palette,
) -> Element<'a, Message> {
    let m = messages(locale);
    let buttons: Vec<Element<'a, Message>> = get_recurrence_units(locale)
        .into_iter()
        .map(|unit| {
            segmented_button(
                unit.label,
                draft.custom_freq == unit.id,
                30.0,
                11.5,
                Message::TaskDialogRepeatFreq(unit.id),
                p,
            )
        })
        .collect();
    row![
        text(m.recurrence_controls.every)
            .size(11.5)
            .font(theme::font(Weight::Normal))
            .color(p.ink.c700),
        container(compact_input(
            "",
            &draft.custom_interval,
            Message::TaskDialogRepeatInterval,
            Length::Fill,
            p,
        ))
        .width(Length::Fixed(72.0)),
        row(buttons).spacing(6.0).width(Length::Fill),
    ]
    .spacing(8.0)
    .align_y(Vertical::Center)
    .width(Length::Fill)
    .into()
}
