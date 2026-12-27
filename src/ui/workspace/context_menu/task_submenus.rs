//! Task context submenu panels: priority, reminder presets, and list picker.

use iced::alignment::Vertical;
use iced::font::Weight;
use iced::widget::{container, row, space, text};
use iced::{Background, Border, Color, Element, Length};

use super::items::{self, ItemVariant};
use crate::app::{ContextMenuAction, MenuScope, Message, RelayApp};
use crate::logic::context_menu::{
    LIST_SUBMENU_MAX_HEIGHT, LIST_SUBMENU_WIDTH, PRIORITY_SUBMENU_WIDTH, REMINDER_SUBMENU_WIDTH,
    reminder_menu_choices,
};
use crate::logic::reminder::{REMINDER_PRESETS, task_has_due_time};
use crate::logic::workspace_data::{Task, TaskPriority, get_priority_options};
use crate::strings::Messages;
use crate::theme::{self, Palette};
use crate::ui::controls::ellipsis_text;
use crate::ui::icons::{Icon, icon};

pub(super) fn priority_dot_color(priority: TaskPriority, p: &Palette) -> Color {
    match priority {
        TaskPriority::P1 => p.p1,
        TaskPriority::P2 => p.p2,
        TaskPriority::P3 => p.p3,
        TaskPriority::P4 => p.ink.c500,
    }
}

pub(super) fn priority_submenu<'a>(
    app: &'a RelayApp,
    task: &Task,
    m: &Messages,
    p: &Palette,
) -> Element<'a, Message> {
    let palette = *p;
    let mut children: Vec<Element<'a, Message>> =
        vec![items::menu_label(m.context_menu.set_priority, p)];
    for (index, option) in get_priority_options(app.settings.locale)
        .into_iter()
        .enumerate()
    {
        let selected = task.priority == option.id;
        let highlighted = app.menu_highlight(MenuScope::ContextSubmenu) == Some(index + 1);
        let dot_color = priority_dot_color(option.id, &palette);
        let dot = container(space())
            .width(Length::Fixed(8.0))
            .height(Length::Fixed(8.0))
            .style(move |_| container::Style {
                background: Some(Background::Color(dot_color)),
                border: Border::default().rounded(4.0),
                ..Default::default()
            });
        let label_block = row![
            text(option.label)
                .size(12.0)
                .line_height(1.5)
                .font(theme::font(Weight::Normal))
                .color(palette.ink.c900),
            text(option.description)
                .size(11.0)
                .line_height(1.5)
                .font(theme::font(Weight::Normal))
                .color(palette.ink.c700),
        ]
        .spacing(4.0)
        .align_y(Vertical::Center);
        let mut parts: Vec<Element<'a, Message>> = vec![
            dot.into(),
            container(label_block).width(Length::Fill).clip(true).into(),
        ];
        if selected {
            parts.push(icon(Icon::Check, 14.0, palette.ink.c950));
        }
        let content = row(parts)
            .spacing(8.0)
            .align_y(Vertical::Center)
            .width(Length::Fill);
        let button = items::item_button(
            content.into(),
            ItemVariant::Default,
            false,
            highlighted,
            Message::ContextMenuAction(ContextMenuAction::SetPriority(task.id.clone(), option.id)),
            p,
        );
        children.push(items::item_frame(button));
    }
    items::menu_panel(children, PRIORITY_SUBMENU_WIDTH, p)
}

pub(super) fn reminder_submenu<'a>(
    app: &'a RelayApp,
    task: &Task,
    m: &Messages,
    p: &Palette,
) -> Element<'a, Message> {
    let mut children: Vec<Element<'a, Message>> = vec![items::menu_label(m.reminder.label, p)];
    if !task_has_due_time(task) {
        children.push(items::plain_item(
            m.reminder.needs_time,
            None,
            ItemVariant::Default,
            items::ItemFlags {
                disabled: true,
                close_submenu: false,
                highlighted: false,
            },
            Message::ContextMenuClose,
            p,
        ));
        return items::menu_panel(children, REMINDER_SUBMENU_WIDTH, p);
    }
    let selected_lead = task.reminder_lead_minutes;
    let mut choices: Vec<(Option<u32>, String)> = reminder_menu_choices(app.settings.locale)
        .into_iter()
        .map(|(lead, label)| (lead, label.to_owned()))
        .collect();
    if let Some(lead) = selected_lead.filter(|lead| !REMINDER_PRESETS.contains(lead)) {
        choices.push((Some(lead), (m.reminder.minutes_before)(lead)));
    }
    for (index, (lead, label)) in choices.into_iter().enumerate() {
        let selected = selected_lead == lead;
        let highlighted = app.menu_highlight(MenuScope::ContextSubmenu) == Some(index + 1);
        let mut parts: Vec<Element<'a, Message>> = vec![
            container(
                text(label)
                    .size(12.0)
                    .line_height(1.5)
                    .font(theme::font(Weight::Medium))
                    .color(p.ink.c900),
            )
            .width(Length::Fill)
            .clip(true)
            .into(),
        ];
        if selected {
            parts.push(icon(Icon::Check, 14.0, p.ink.c950));
        }
        let content = row(parts)
            .spacing(8.0)
            .align_y(Vertical::Center)
            .width(Length::Fill);
        let button = items::item_button(
            content.into(),
            ItemVariant::Default,
            false,
            highlighted,
            Message::ContextMenuAction(ContextMenuAction::SetReminder(task.id.clone(), lead)),
            p,
        );
        children.push(items::item_frame(button));
    }
    items::scroll_menu_panel(children, REMINDER_SUBMENU_WIDTH, LIST_SUBMENU_MAX_HEIGHT, p)
}

pub(super) fn list_submenu<'a>(
    app: &'a RelayApp,
    task: &Task,
    m: &Messages,
    p: &Palette,
) -> Element<'a, Message> {
    let mut children: Vec<Element<'a, Message>> =
        vec![items::menu_label(m.context_menu.choose_list, p)];
    if app.data.lists.is_empty() {
        children.push(items::plain_item(
            m.context_menu.no_lists,
            None,
            ItemVariant::Default,
            items::ItemFlags {
                disabled: true,
                close_submenu: false,
                highlighted: false,
            },
            Message::ContextMenuClose,
            p,
        ));
    } else {
        for (index, list) in app.data.lists.iter().enumerate() {
            let selected = task.list_id == list.id;
            let highlighted = app.menu_highlight(MenuScope::ContextSubmenu) == Some(index + 1);
            let mut parts: Vec<Element<'a, Message>> = vec![
                icon(list.icon.icon(), 13.0, p.ink.c700),
                container(ellipsis_text(
                    list.name.clone(),
                    12.0,
                    theme::font(Weight::Normal),
                    p.ink.c900,
                ))
                .width(Length::Fill)
                .clip(true)
                .into(),
            ];
            if selected {
                parts.push(icon(Icon::Check, 14.0, p.ink.c950));
            }
            let content = row(parts)
                .spacing(8.0)
                .align_y(Vertical::Center)
                .width(Length::Fill);
            let button = items::item_button(
                content.into(),
                ItemVariant::Default,
                false,
                highlighted,
                Message::ContextMenuAction(ContextMenuAction::MoveToList(
                    task.id.clone(),
                    list.id.clone(),
                )),
                p,
            );
            children.push(items::item_frame(button));
        }
    }
    items::scroll_menu_panel(children, LIST_SUBMENU_WIDTH, LIST_SUBMENU_MAX_HEIGHT, p)
}
