//! Per-task reminder field for the task create/edit dialog.

use iced::alignment::Vertical;
use iced::font::Weight;
use iced::widget::{column, container, text};
use iced::{Background, Border, Element, Length, Padding};

use super::task_dialog_fields::{compact_input, field_label};
use crate::app::{Message, RelayApp, TaskDialogDropdown, TaskDialogState};
use crate::logic::reminder::{
    ReminderChoice, parse_custom_reminder_minutes, reminder_select_choices,
};
use crate::strings::messages;
use crate::theme::{self, Palette};
use crate::ui::overlay::{SelectConfig, SelectEvents, SelectOption, select};

const DIALOG_FIELD_WIDTH: f32 = 447.0;

pub(super) fn reminder_field<'a>(
    app: &'a RelayApp,
    dialog: &'a TaskDialogState,
    p: &Palette,
) -> Element<'a, Message> {
    let m = messages(app.settings.locale);
    let has_due_time = !dialog.due_date.trim().is_empty() && !dialog.due_time.trim().is_empty();
    if !has_due_time {
        let palette = *p;
        let disabled = container(
            text(m.reminder.needs_time)
                .size(12.0)
                .font(theme::font(Weight::Normal))
                .color(p.ink.c500),
        )
        .width(Length::Fill)
        .height(Length::Fixed(36.0))
        .padding(Padding::from([0, 12]))
        .align_y(Vertical::Center)
        .style(move |_| container::Style {
            background: Some(Background::Color(palette.background)),
            border: Border {
                color: palette.ink.c200,
                width: 1.0,
                radius: 9.0.into(),
            },
            ..Default::default()
        });
        return column![field_label(m.reminder.label, false, p), disabled]
            .spacing(6.0)
            .width(Length::Fill)
            .into();
    }

    let items = reminder_select_choices(app.settings.locale);
    let options: Vec<SelectOption<'a, ReminderChoice>> = items
        .iter()
        .map(|&(choice, label)| SelectOption::new(choice, label))
        .collect();
    let select_widget = select(
        m.reminder.none,
        options,
        Some(&dialog.reminder_choice),
        SelectConfig::new(
            dialog.open_dropdown == Some(TaskDialogDropdown::Reminder),
            SelectEvents {
                on_open: Message::TaskDialogReminderToggle,
                on_dismiss: Message::TaskDialogDropdownClose,
            },
            Length::Fill,
            DIALOG_FIELD_WIDTH,
        )
        .highlighted(app.menu_highlight(crate::app::MenuScope::TaskDialogReminder)),
        Message::TaskDialogReminderSelected,
        p,
    );
    let mut fields: Vec<Element<'a, Message>> =
        vec![field_label(m.reminder.label, false, p), select_widget];
    if dialog.reminder_choice == ReminderChoice::Custom {
        fields.push(compact_input(
            m.reminder.custom_minutes_placeholder,
            &dialog.reminder_custom_minutes,
            Message::TaskDialogReminderCustomChanged,
            Length::Fill,
            p,
        ));
        if !dialog.reminder_custom_minutes.trim().is_empty()
            && parse_custom_reminder_minutes(&dialog.reminder_custom_minutes).is_none()
        {
            fields.push(
                text(m.reminder.custom_invalid_error)
                    .size(11.0)
                    .font(theme::font(Weight::Normal))
                    .color(p.ink.c700)
                    .into(),
            );
        }
    }
    column(fields).spacing(6.0).width(Length::Fill).into()
}
