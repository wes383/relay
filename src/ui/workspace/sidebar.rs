//! Sidebar shell: width reveal between the expanded body and collapsed rail.

use iced::alignment::Vertical;
use iced::font::Weight;
use iced::widget::{button as iced_button, column, container, mouse_area, row, space, text};
use iced::{Element, Length, Padding};

use super::sidebar_header::{new_task_button, new_task_row, top_actions};
use super::sidebar_lists::{lists_header, lists_scroll};
use super::sidebar_rail::sidebar_rail;
use super::sidebar_style::sidebar_item_style;
use crate::app::{Message, RelayApp};
use crate::logic::layout::{self, ResizeTarget};
use crate::logic::sidebar as sidebar_data;
use crate::logic::workspace_data::{NavIconKey, NavId, NavItemMeta, get_workspace_nav};
use crate::strings::messages;
use crate::theme::{self, Palette};
use crate::ui::controls::{ResizeEdge, RevealAnchor, resize_handle, reveal_height, reveal_width};
use crate::ui::icons::{Icon, icon_inherit};

pub(super) fn sidebar<'a>(app: &'a RelayApp, p: &Palette) -> Element<'a, Message> {
    let progress = app.sidebar_panel_progress();
    let collapsed_width = f32::from(layout::SIDEBAR_COLLAPSED_WIDTH);
    let expanded_width = f32::from(layout::clamp_sidebar_width(app.layout.sidebar_width));
    let (body, anchor) = if app.layout.sidebar_collapsed {
        (
            container(sidebar_rail(app, p))
                .width(Length::Fixed(collapsed_width))
                .height(Length::Fill)
                .padding(Padding {
                    top: 10.0,
                    ..Padding::ZERO
                }),
            RevealAnchor::Center,
        )
    } else {
        (
            container(sidebar_body(app, p, false))
                .width(Length::Fill)
                .height(Length::Fill)
                .padding(Padding {
                    top: 10.0,
                    ..Padding::ZERO
                }),
            RevealAnchor::Left,
        )
    };
    let reveal = reveal_width(body, collapsed_width, expanded_width, progress, anchor);
    mouse_area(reveal)
        .on_enter(Message::SidebarHover(true))
        .on_exit(Message::SidebarHover(false))
        .into()
}

/// Top-layer handle whose line sits exactly over the right panel's left border.
pub(super) fn resize_handle_overlay<'a>(
    app: &'a RelayApp,
    p: &Palette,
) -> Option<Element<'a, Message>> {
    if !layout::sidebar_visible(app.tier()) {
        return None;
    }
    let collapsed = app.layout.sidebar_collapsed;
    let progress = app.sidebar_panel_progress();
    if (collapsed && progress > 0.001) || (!collapsed && progress < 0.999) {
        return None;
    }
    let width = if collapsed {
        f32::from(layout::SIDEBAR_COLLAPSED_WIDTH)
    } else {
        layout::effective_sidebar_width(false, app.layout.sidebar_width)
    };
    let hit_width = 8.0;
    let left = (width - hit_width / 2.0).max(0.0);
    let handle = resize_handle(
        ResizeEdge::Center,
        hit_width,
        app.is_resizing(ResizeTarget::Sidebar),
        layout::SIDEBAR_HANDLE_INSET,
        layout::SIDEBAR_HANDLE_FADE,
        |point| Message::ResizeStart(ResizeTarget::Sidebar, point.x),
        p,
    );
    Some(
        row![
            space().width(Length::Fixed(left)).height(Length::Fill),
            handle,
            space().width(Length::Fill).height(Length::Fill),
        ]
        .width(Length::Fill)
        .height(Length::Fill)
        .into(),
    )
}

pub(super) fn sidebar_sheet<'a>(app: &'a RelayApp, p: &Palette) -> Element<'a, Message> {
    let body = container(sidebar_body(app, p, true))
        .width(Length::Fill)
        .height(Length::Fill);
    let hover_area = mouse_area(body)
        .on_enter(Message::SidebarHover(true))
        .on_exit(Message::SidebarHover(false));
    container(hover_area)
        .width(Length::Fill)
        .height(Length::Fill)
        .into()
}

fn sidebar_body<'a>(app: &'a RelayApp, p: &Palette, sheet: bool) -> Element<'a, Message> {
    let m = messages(app.settings.locale);
    let counts = sidebar_data::nav_counts(&app.data, &app.today);
    let nav_rows: Vec<Element<'a, Message>> = get_workspace_nav(app.settings.locale)
        .into_iter()
        .map(|item| {
            let count = match item.id {
                NavId::MyTasks => counts.my_tasks,
                NavId::Today => counts.today,
                NavId::Completed => counts.completed,
            };
            nav_row(app, item, count, p)
        })
        .collect();
    let nav = column(nav_rows)
        .spacing(2.0)
        .padding(Padding {
            top: if sheet { 0.0 } else { 12.0 },
            left: 10.0,
            right: 10.0,
            ..Padding::ZERO
        })
        .width(Length::Fill);

    let lists_body: Element<'a, Message> =
        reveal_height(lists_scroll(app, m, p, sheet), app.lists_section_progress());

    let new_task: Element<'a, Message> = if sheet {
        container(new_task_button(m, p))
            .width(Length::Fill)
            .padding(Padding {
                top: 4.0,
                bottom: 8.0,
                left: 10.0,
                right: 10.0,
            })
            .into()
    } else {
        new_task_row(m, p)
    };
    let mut sections: Vec<Element<'a, Message>> = Vec::new();
    if sheet {
        sections.push(top_actions(m, p));
    }
    sections.extend([new_task, nav.into(), lists_header(app, m, p), lists_body]);
    column(sections)
        .width(Length::Fill)
        .height(Length::Fill)
        .into()
}

fn nav_row<'a>(
    app: &'a RelayApp,
    item: NavItemMeta,
    count: usize,
    p: &Palette,
) -> Element<'a, Message> {
    let active =
        !app.settings_open() && app.active_list_id().is_none() && app.active_nav() == item.id;
    let focus_visible = app.sidebar_focus_visible(&crate::app::SidebarFocusTarget::Nav(item.id));
    let palette = *p;
    let content = container(
        row![
            icon_inherit(nav_icon(item.icon), 15.0, 1.9),
            text(item.label)
                .size(12.5)
                .font(theme::font(if active {
                    Weight::Medium
                } else {
                    Weight::Normal
                }))
                .color(if active {
                    palette.ink.c950
                } else {
                    palette.ink.c850
                })
                .wrapping(iced::widget::text::Wrapping::None),
            space().width(Length::Fill),
            text(count.to_string())
                .size(10.0)
                .font(theme::font(Weight::Normal))
                .color(if active {
                    palette.ink.c850
                } else {
                    palette.ink.c700
                }),
        ]
        .spacing(8.0)
        .align_y(Vertical::Center)
        .width(Length::Fill),
    )
    .padding(Padding {
        left: 8.0,
        right: 8.0,
        ..Padding::ZERO
    })
    .height(Length::Fill)
    .align_y(Vertical::Center);

    iced_button(content)
        .width(Length::Fill)
        .height(Length::Fixed(32.0))
        .padding(0)
        .on_press(Message::SelectNav(item.id))
        .style(sidebar_item_style(palette, active, focus_visible))
        .into()
}

fn nav_icon(icon_key: NavIconKey) -> Icon {
    match icon_key {
        NavIconKey::Tasks => Icon::ListTodo,
        NavIconKey::Today => Icon::CalendarDays,
        NavIconKey::Completed => Icon::CircleCheck,
    }
}
