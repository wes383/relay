//! List view body: grouped or flat task rows and collapsible group headers.

use iced::alignment::Vertical;
use iced::font::Weight;
use iced::widget::{button as iced_button, column, container, row, text};
use iced::{Background, Border, Element, Length, Padding};

use super::list_actions::{completed_empty_state, empty_state, new_task_row};
use super::task_row::task_row;
use crate::app::{Message, RelayApp};
use crate::logic::animation::ChevronRotation;
use crate::logic::layout;
use crate::logic::workspace_view::{TaskGroupView, WorkspaceView};
use crate::strings::Messages;
use crate::theme::{self, Palette};
use crate::ui::controls::{reveal_height, rotating_chevron};
use crate::ui::icons::{Icon, icon};

pub(super) fn is_empty_view(view: &WorkspaceView<'_>) -> bool {
    if view.flat_mode {
        view.flat_tasks.is_empty()
    } else {
        view.groups.is_empty()
    }
}

pub(super) fn task_list_body<'a>(
    app: &'a RelayApp,
    view: &WorkspaceView<'a>,
    m: &'static Messages,
    p: &Palette,
) -> Element<'a, Message> {
    let today_date = crate::logic::date_key::parse_date_key(&app.today).expect("valid date key");
    if view.flat_mode {
        return flat_list(app, view, today_date, m, p);
    }
    grouped_list(app, view, today_date, m, p)
}

fn flat_list<'a>(
    app: &'a RelayApp,
    view: &WorkspaceView<'a>,
    today_date: chrono::NaiveDate,
    m: &'static Messages,
    p: &Palette,
) -> Element<'a, Message> {
    if view.flat_tasks.is_empty() {
        let card = if view.is_completed_view {
            completed_empty_state(m, p)
        } else {
            empty_state(m, p)
        };
        return container(card)
            .width(Length::Fill)
            .height(Length::Fill)
            .padding(Padding {
                top: 4.0,
                ..Padding::ZERO
            })
            .into();
    }

    let mut rows: Vec<Element<'a, Message>> = Vec::with_capacity(view.flat_tasks.len() + 1);
    for task in &view.flat_tasks {
        rows.push(task_row(app, view, task, today_date, m, p));
    }
    if !view.is_completed_view {
        rows.push(new_task_row(m, p));
    }
    column(rows).spacing(2.0).width(Length::Fill).into()
}

fn grouped_list<'a>(
    app: &'a RelayApp,
    view: &WorkspaceView<'a>,
    today_date: chrono::NaiveDate,
    m: &'static Messages,
    p: &Palette,
) -> Element<'a, Message> {
    if view.groups.is_empty() {
        return container(empty_state(m, p))
            .width(Length::Fill)
            .height(Length::Fill)
            .padding(Padding {
                top: 4.0,
                ..Padding::ZERO
            })
            .into();
    }

    let mut sections: Vec<Element<'a, Message>> = Vec::with_capacity(view.groups.len());
    for group in &view.groups {
        sections.push(task_group_section(app, view, group, today_date, m, p));
    }
    column(sections).spacing(24.0).width(Length::Fill).into()
}

fn task_group_section<'a>(
    app: &'a RelayApp,
    view: &WorkspaceView<'a>,
    group: &TaskGroupView<'a>,
    today_date: chrono::NaiveDate,
    m: &'static Messages,
    p: &Palette,
) -> Element<'a, Message> {
    let collapsible = group.collapsible != Some(false);
    let collapsed = collapsible && app.is_group_collapsed(&group.id);
    let header = group_header(app, group, collapsible, collapsed, p);
    if !collapsible {
        let mut rows: Vec<Element<'a, Message>> = Vec::with_capacity(group.tasks.len());
        for task in &group.tasks {
            rows.push(task_row(app, view, task, today_date, m, p));
        }
        return column![header, column(rows).spacing(2.0).width(Length::Fill)]
            .spacing(6.0)
            .width(Length::Fill)
            .into();
    }

    // Keep the body mounted inside the clipped reveal so collapse animates to 0
    // instead of unmounting rows immediately.
    let mut rows: Vec<Element<'a, Message>> = Vec::with_capacity(group.tasks.len());
    for task in &group.tasks {
        rows.push(task_row(app, view, task, today_date, m, p));
    }
    let body = reveal_height(
        column(rows).spacing(2.0).width(Length::Fill),
        app.group_reveal_progress(&group.id, !collapsed),
    );
    column![header, body]
        .spacing(6.0)
        .width(Length::Fill)
        .into()
}

fn group_header<'a>(
    app: &'a RelayApp,
    group: &TaskGroupView<'_>,
    collapsible: bool,
    collapsed: bool,
    p: &Palette,
) -> Element<'a, Message> {
    let wide = app.window_width() >= layout::COMPACT_MIN_WIDTH;
    let mut parts: Vec<Element<'a, Message>> = Vec::new();
    if collapsible {
        parts.push(group_toggle_button(&group.id, collapsed, p));
    } else {
        parts.push(
            container(iced::widget::space())
                .width(Length::Fixed(24.0))
                .height(Length::Fixed(24.0))
                .into(),
        );
    }
    parts.push(
        text(group.label.clone())
            .size(12.5)
            .font(theme::font(Weight::Medium))
            .color(p.ink.c900)
            .into(),
    );
    parts.push(
        text(group.tasks.len().to_string())
            .size(11.0)
            .font(theme::font(Weight::Normal))
            .color(p.ink.c700)
            .into(),
    );
    if group.allow_add == Some(true) {
        parts.push(iced::widget::space().width(Length::Fill).into());
        parts.push(group_add_button(&group.id, p));
    }
    container(
        row(parts)
            .spacing(6.0)
            .align_y(Vertical::Center)
            .width(Length::Fill),
    )
    .width(Length::Fill)
    .height(Length::Fixed(if wide { 32.0 } else { 36.0 }))
    .padding(Padding {
        top: 0.0,
        bottom: 0.0,
        left: if wide { 12.0 } else { 0.0 },
        right: if wide { 12.0 } else { 0.0 },
    })
    .into()
}

fn group_toggle_button<'a>(group_id: &str, collapsed: bool, p: &Palette) -> Element<'a, Message> {
    let palette = *p;
    let glyph = rotating_chevron(
        15.0,
        palette.ink.c700,
        2.0,
        !collapsed,
        ChevronRotation::Disclosure,
    );
    iced_button(container(glyph).center(Length::Fill))
        .width(Length::Fixed(24.0))
        .height(Length::Fixed(24.0))
        .padding(0)
        .on_press(Message::ToggleGroup(group_id.to_owned()))
        .style(move |_, status| {
            let hovered = matches!(
                status,
                iced::widget::button::Status::Hovered | iced::widget::button::Status::Pressed
            );
            iced::widget::button::Style {
                background: hovered.then_some(Background::Color(palette.ink.c150)),
                text_color: palette.ink.c900,
                border: Border::default().rounded(7.0),
                shadow: iced::Shadow::default(),
                snap: true,
            }
        })
        .into()
}

fn group_add_button<'a>(group_id: &str, p: &Palette) -> Element<'a, Message> {
    let palette = *p;
    let glyph = icon(Icon::Plus, 16.0, palette.ink.c700);
    iced_button(container(glyph).center(Length::Fill))
        .width(Length::Fixed(28.0))
        .height(Length::Fixed(28.0))
        .padding(0)
        .on_press(Message::StartGroupNewTask(group_id.to_owned()))
        .style(move |_, status| {
            let hovered = matches!(
                status,
                iced::widget::button::Status::Hovered | iced::widget::button::Status::Pressed
            );
            iced::widget::button::Style {
                background: hovered.then_some(Background::Color(palette.ink.c150)),
                text_color: palette.ink.c900,
                border: Border::default().rounded(8.0),
                shadow: iced::Shadow::default(),
                snap: true,
            }
        })
        .into()
}
