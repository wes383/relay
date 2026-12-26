//! Per-task reminder picker shown inside the inspector popover.

use iced::alignment::Vertical;
use iced::font::Weight;
use iced::widget::{column, container, row, text};
use iced::{Element, Length, Padding};

use super::editor_controls::compact_input;
use super::style::{divider, option_button, primary_button};
use crate::app::{Message, RelayApp};
use crate::logic::reminder::{REMINDER_PRESETS, parse_custom_reminder_minutes};
use crate::strings::messages;
use crate::theme::{self, Palette};
use crate::ui::icons::{Icon, icon};

pub(super) fn reminder_editor<'a>(app: &'a RelayApp, p: &Palette) -> Element<'a, Message> {
    let m = messages(app.settings.locale);
    let Some(task) = app.selected_task() else {
        return column![].into();
    };
    let has_due_time = task
        .due_date
        .as_deref()
        .is_some_and(|value| !value.is_empty())
        && task
            .due_time
            .as_deref()
            .is_some_and(|value| !value.is_empty());
    if !has_due_time {
        return container(
            text(m.reminder.needs_time_hint)
                .size(12.0)
                .font(theme::font(Weight::Normal))
                .color(p.ink.c700),
        )
        .padding(Padding::from([8, 8]))
        .into();
    }

    let selected = task.reminder_lead_minutes;
    let mut option_rows: Vec<Element<'a, Message>> = vec![reminder_option_row(
        m.reminder.none.to_owned(),
        selected.is_none(),
        Message::InspectorReminderSelected(None),
        p,
    )];
    for &lead in REMINDER_PRESETS {
        let label = if lead == 0 {
            m.reminder.at_due_time.to_owned()
        } else {
            (m.reminder.minutes_before)(lead)
        };
        option_rows.push(reminder_option_row(
            label,
            selected == Some(lead),
            Message::InspectorReminderSelected(Some(lead)),
            p,
        ));
    }
    let custom_selected = selected.is_some_and(|lead| !REMINDER_PRESETS.contains(&lead));
    if let Some(lead) = selected.filter(|_| custom_selected) {
        option_rows.push(reminder_option_row(
            (m.reminder.minutes_before)(lead),
            true,
            Message::InspectorReminderSelected(Some(lead)),
            p,
        ));
    }

    let custom_input = app.inspector().reminder_custom_input.as_str();
    let can_save_custom = parse_custom_reminder_minutes(custom_input).is_some();
    let custom_row = row![
        container(compact_input(
            m.reminder.custom_minutes_placeholder,
            custom_input,
            Message::InspectorReminderCustomChanged,
            None,
            Some(Message::InspectorReminderCustomSave),
            Length::Fill,
            p,
        ))
        .width(Length::Fill),
        primary_button(
            m.common.save,
            can_save_custom,
            Message::InspectorReminderCustomSave,
            p,
        ),
    ]
    .spacing(8.0)
    .align_y(Vertical::Center)
    .width(Length::Fill);

    column![
        column(option_rows).spacing(2.0).width(Length::Fill),
        divider(p.line_subtle),
        container(custom_row)
            .width(Length::Fill)
            .padding(Padding::from([6, 2])),
    ]
    .width(Length::Fill)
    .into()
}

fn reminder_option_row<'a>(
    label: String,
    selected: bool,
    on_press: Message,
    p: &Palette,
) -> Element<'a, Message> {
    let palette = *p;
    let label_color = if selected {
        palette.background
    } else {
        palette.ink.c900
    };
    let mut parts: Vec<Element<'a, Message>> = vec![
        container(
            text(label)
                .size(12.0)
                .font(theme::font(Weight::Medium))
                .color(label_color),
        )
        .width(Length::Fill)
        .into(),
    ];
    if selected {
        parts.push(icon(Icon::Check, 14.0, palette.background));
    }
    option_button(
        row(parts)
            .spacing(8.0)
            .align_y(Vertical::Center)
            .width(Length::Fill),
        selected,
        on_press,
        &palette,
    )
}
