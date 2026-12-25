//! Collapsed sidebar rail: centered icon buttons for New Task, Search, nav,
//! and lists, with Settings pinned to the bottom.

use iced::alignment::Horizontal;
use iced::widget::scrollable::{Direction, Scrollbar};
use iced::widget::{button as iced_button, column, container, scrollable, space};
use iced::{Background, Element, Length, Padding};

use super::sidebar_style::{icon_button, rail_item_style};
use crate::app::{Message, RelayApp};
use crate::logic::workspace_data::{NavId, get_workspace_nav};
use crate::strings::messages;
use crate::theme::Palette;
use crate::ui::controls::{scrollable_style_with_visibility, tooltip_with_shortcut};
use crate::ui::icons::{Icon, icon, icon_inherit};

pub(super) fn sidebar_rail<'a>(app: &'a RelayApp, p: &Palette) -> Element<'a, Message> {
    let m = messages(app.settings.locale);
    let palette = *p;
    let new_task = tooltip_with_shortcut(
        icon_button(
            icon_inherit(Icon::SquarePen, 14.0, 1.9),
            32.0,
            8.0,
            palette.ink.c200,
            palette.ink.c700,
            palette.ink.c950,
            Message::StartNewTask,
        ),
        m.common.new_task,
        Some("C"),
        iced::widget::tooltip::Position::Right,
        p,
    );
    let search = tooltip_with_shortcut(
        icon_button(
            icon_inherit(Icon::Search, 14.0, 1.9),
            32.0,
            8.0,
            palette.ink.c200,
            palette.ink.c700,
            palette.ink.c950,
            Message::CommandPaletteOpen,
        ),
        m.sidebar.search,
        Some("Ctrl K"),
        iced::widget::tooltip::Position::Right,
        p,
    );
    let settings = tooltip_with_shortcut(
        icon_button(
            icon_inherit(Icon::Settings, 14.0, 1.9),
            32.0,
            8.0,
            palette.ink.c200,
            palette.ink.c700,
            palette.ink.c950,
            Message::OpenSettings,
        ),
        m.settings.title,
        None,
        iced::widget::tooltip::Position::Right,
        p,
    );
    let mut items: Vec<Element<'a, Message>> = get_workspace_nav(app.settings.locale)
        .into_iter()
        .map(|item| {
            let active = !app.settings_open()
                && app.active_list_id().is_none()
                && app.active_nav() == item.id;
            let glyph = icon_inherit(nav_icon(item.id), 15.0, 1.9);
            tooltip_with_shortcut(
                rail_button(glyph, active, Message::SelectNav(item.id), p),
                item.label,
                None,
                iced::widget::tooltip::Position::Right,
                p,
            )
        })
        .collect();
    if !app.data.lists.is_empty() {
        items.push(divider(p));
    }
    items.extend(app.data.lists.iter().map(|list| {
        let active = !app.settings_open() && app.active_list_id() == Some(list.id.as_str());
        let glyph = icon(list.icon.icon(), 15.0, palette.ink.c700);
        tooltip_with_shortcut(
            rail_button(glyph, active, Message::SelectList(list.id.clone()), p),
            list.name.as_str(),
            None,
            iced::widget::tooltip::Position::Right,
            p,
        )
    }));

    let scroll = scrollable(
        column(items)
            .spacing(4.0)
            .align_x(Horizontal::Center)
            .width(Length::Fill)
            .padding(Padding {
                bottom: 12.0,
                left: 6.0,
                right: 6.0,
                ..Padding::ZERO
            }),
    )
    .direction(Direction::Vertical(Scrollbar::hidden()))
    .width(Length::Fill)
    .height(Length::Fill)
    .style(scrollable_style_with_visibility(*p, false));

    column![
        container(
            column![new_task, search]
                .spacing(4.0)
                .align_x(Horizontal::Center)
        )
        .width(Length::Fill)
        .padding(Padding {
            top: 4.0,
            bottom: 8.0,
            ..Padding::ZERO
        })
        .align_x(Horizontal::Center),
        scroll,
        container(settings)
            .width(Length::Fill)
            .padding(Padding {
                top: 6.0,
                bottom: 10.0,
                ..Padding::ZERO
            })
            .align_x(Horizontal::Center),
    ]
    .width(Length::Fill)
    .height(Length::Fill)
    .into()
}

fn rail_button<'a>(
    glyph: Element<'a, Message>,
    active: bool,
    message: Message,
    p: &Palette,
) -> Element<'a, Message> {
    let palette = *p;
    iced_button(container(glyph).center(Length::Fill))
        .width(Length::Fixed(32.0))
        .height(Length::Fixed(32.0))
        .padding(0)
        .on_press(message)
        .style(rail_item_style(palette, active))
        .into()
}

fn divider<'a>(p: &Palette) -> Element<'a, Message> {
    let color = p.ink.c250;
    container(
        container(space())
            .width(Length::Fixed(20.0))
            .height(Length::Fixed(1.0))
            .style(move |_| container::Style {
                background: Some(Background::Color(color)),
                ..Default::default()
            }),
    )
    .padding(Padding {
        top: 4.0,
        bottom: 4.0,
        ..Padding::ZERO
    })
    .into()
}

fn nav_icon(id: NavId) -> Icon {
    match id {
        NavId::MyTasks => Icon::ListTodo,
        NavId::Today => Icon::CalendarDays,
        NavId::Completed => Icon::CircleCheck,
    }
}
