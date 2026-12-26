//! Sidebar lists section: collapsible header, scrolling rows, and row actions.

use iced::alignment::{Horizontal, Vertical};
use iced::font::Weight;
use iced::widget::scrollable::Direction;
use iced::widget::{
    button as iced_button, column, container, mouse_area, row, scrollable, space, stack, text,
};
use iced::{Border, Element, Length, Padding, Vector};

use super::sidebar_style::icon_button;
use crate::app::{Message, RelayApp};
use crate::logic::animation::ChevronRotation;
use crate::logic::sidebar as sidebar_data;
use crate::logic::workspace_data::ListMeta;
use crate::strings::Messages;
use crate::theme::{self, Palette};
use crate::ui::controls::{
    ellipsis_text, hover_area, menu_scrollbar, rotating_chevron, scrollable_style_with_visibility,
    sidebar_row_surface, tooltip_with_shortcut, translate,
};
use crate::ui::icons::{Icon, icon_inherit};
use crate::ui::overlay::{AnchorAlign, dropdown_menu};

pub(super) fn lists_header<'a>(
    app: &'a RelayApp,
    m: &'static Messages,
    p: &Palette,
) -> Element<'a, Message> {
    let palette = *p;
    let open = !app.lists_collapsed();
    let chevron = rotating_chevron(
        12.0,
        palette.ink.c700,
        1.9,
        open,
        ChevronRotation::Disclosure,
    );
    let label = iced_button(
        row![
            text(m.sidebar.lists)
                .size(10.5)
                .font(theme::font(Weight::Medium)),
            chevron,
        ]
        .spacing(4.0)
        .align_y(Vertical::Center),
    )
    .padding(Padding::from([2, 0]))
    .style(move |_, status| {
        let hovered = matches!(
            status,
            iced::widget::button::Status::Hovered | iced::widget::button::Status::Pressed
        );
        iced::widget::button::Style {
            background: None,
            text_color: if hovered {
                palette.ink.c800
            } else {
                palette.ink.c700
            },
            border: Border::default().rounded(6.0),
            shadow: iced::Shadow::default(),
            snap: true,
        }
    })
    .on_press(Message::ToggleListsCollapsed);

    let plus = tooltip_with_shortcut(
        icon_button(
            icon_inherit(Icon::Plus, 12.0, 2.0),
            24.0,
            7.0,
            palette.ink.c250,
            palette.ink.c700,
            palette.ink.c900,
            Message::NewList,
        ),
        m.sidebar.new_list,
        None,
        iced::widget::tooltip::Position::Right,
        p,
    );
    container(
        row![label, space().width(Length::Fill), plus]
            .width(Length::Fill)
            .align_y(Vertical::Center),
    )
    .padding(Padding {
        top: 24.0,
        right: 10.0,
        bottom: 6.0,
        left: 18.0,
    })
    .width(Length::Fill)
    .into()
}

pub(super) fn lists_scroll<'a>(
    app: &'a RelayApp,
    m: &'static Messages,
    p: &Palette,
    sheet: bool,
) -> Element<'a, Message> {
    let counts = app.sidebar_counts();
    let rows: Vec<Element<'a, Message>> = app
        .sidebar_display_lists()
        .into_iter()
        .map(|list| {
            let count = counts.list_count(&list.id);
            list_row(app, list, count, m, p, sheet)
        })
        .collect();
    let list_column = column(rows)
        .spacing(2.0)
        .width(Length::Fill)
        .padding(Padding {
            right: 8.0,
            bottom: 12.0,
            ..Padding::ZERO
        });
    let scroll = scrollable(list_column)
        .direction(Direction::Vertical(menu_scrollbar()))
        .width(Length::Fill)
        .height(Length::Fill)
        .style(scrollable_style_with_visibility(*p, app.sidebar_hovered()));
    container(scroll)
        .width(Length::Fill)
        .height(Length::Fill)
        .padding(Padding {
            top: 2.0,
            bottom: 2.0,
            left: 10.0,
            right: 2.0,
        })
        .into()
}

fn list_row<'a>(
    app: &'a RelayApp,
    list: &'a ListMeta,
    count: usize,
    _m: &'static Messages,
    p: &Palette,
    sheet: bool,
) -> Element<'a, Message> {
    let palette = *p;
    let row_height = if sheet { 36.0 } else { 32.0 };
    let active = !app.settings_open() && app.active_list_id() == Some(list.id.as_str());
    let menu_open = app.list_menu_open() == Some(list.id.as_str());
    let dragging_active = app.list_drag_active();
    let hovered_row = app.sidebar_list_hovered(&list.id);
    let focus_visible =
        app.sidebar_focus_visible(&crate::app::SidebarFocusTarget::List(list.id.clone()));
    let chrome = sidebar_data::list_row_affordances(
        dragging_active,
        menu_open,
        focus_visible,
        sheet,
        hovered_row,
    );

    let label = container(ellipsis_text(
        list.name.clone(),
        12.5,
        theme::font(if active {
            Weight::Medium
        } else {
            Weight::Normal
        }),
        if active || hovered_row {
            palette.ink.c950
        } else {
            palette.ink.c850
        },
    ))
    .width(Length::Fill)
    .clip(true);

    let select_content = container(
        row![icon_inherit(list.icon.icon(), 14.0, 1.9), label,]
            .spacing(8.0)
            .align_y(Vertical::Center)
            .width(Length::Fill),
    )
    .padding(Padding {
        left: 8.0,
        right: if sheet { 60.0 } else { 28.0 },
        ..Padding::ZERO
    })
    .height(Length::Fixed(row_height))
    .align_y(Vertical::Center);
    let press_id = list.id.clone();
    let row_pitch = row_height + 2.0;
    let select = sidebar_row_surface(
        select_content,
        active,
        p,
        dragging_active,
        focus_visible,
        8.0,
        move |cursor, _local, _width| Message::ListRowPressed(press_id.clone(), row_pitch, cursor),
    );

    let count_content: Element<'a, Message> = if chrome.count {
        text(count.to_string())
            .size(10.0)
            .font(theme::font(Weight::Normal))
            .color(if active {
                palette.ink.c850
            } else {
                palette.ink.c700
            })
            .into()
    } else {
        space().into()
    };
    let count_overlay = container(count_content)
        .width(Length::Fill)
        .height(Length::Fill)
        .align_x(Horizontal::Right)
        .align_y(Vertical::Center)
        .padding(Padding {
            right: if sheet { 40.0 } else { 8.0 },
            ..Padding::ZERO
        });
    let trigger_size = if sheet { 36.0 } else { 24.0 };
    let trigger_tint = palette.ink.c750;
    let trigger_overlay = if chrome.menu_trigger {
        let trigger = icon_button(
            icon_inherit(Icon::Ellipsis, 14.0, 2.0),
            trigger_size,
            6.0,
            palette.ink.c150,
            trigger_tint,
            palette.ink.c950,
            Message::ToggleListMenu(list.id.clone()),
        );
        let menu = dropdown_menu(
            trigger,
            menu_open,
            app.list_menu_entries(&list.id),
            Message::CloseListMenu,
            AnchorAlign::End,
            p,
        );
        container(menu)
            .width(Length::Fill)
            .height(Length::Fill)
            .align_x(Horizontal::Right)
            .align_y(Vertical::Center)
            .padding(Padding {
                right: if sheet { 0.0 } else { 4.0 },
                ..Padding::ZERO
            })
    } else {
        container(space()).width(Length::Fill).height(Length::Fill)
    };

    let row: Element<'a, Message> = stack![select, count_overlay, trigger_overlay]
        .width(Length::Fill)
        .height(Length::Fixed(row_height))
        .into();
    let row: Element<'a, Message> = if dragging_active {
        let hover_id = list.id.clone();
        let exit_id = list.id.clone();
        let half = row_height / 2.0;
        hover_area(
            row,
            move |local| Message::ListRowHover(hover_id.clone(), local.y < half),
            Message::ListRowHoverExit(exit_id),
        )
    } else {
        let enter_id = list.id.clone();
        let exit_id = list.id.clone();
        mouse_area(row)
            .on_enter(Message::SidebarListHover(enter_id, true))
            .on_exit(Message::SidebarListHover(exit_id, false))
            .into()
    };
    translate(
        super::context_menu::list_context_trigger(&list.id, row),
        Vector::new(0.0, app.list_row_offset(&list.id)),
    )
}
