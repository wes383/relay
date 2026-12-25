//! Board task card surface.

use iced::alignment::{Horizontal, Vertical};
use iced::font::Weight;
use iced::widget::text::Wrapping;
use iced::widget::{button as iced_button, column, container, row, space, stack, text};
use iced::{Background, Border, Color, Element, Length, Padding, Shadow};

use super::status_icon::status_icon;
use crate::app::{Message, RelayApp};
use crate::logic::layout;
use crate::logic::task_row::derive_task_row_time;
use crate::logic::workspace_data::{SortKey, Task};
use crate::logic::workspace_view::WorkspaceView;
use crate::strings::Messages;
use crate::theme::{self, Palette};
use crate::ui::controls::{ellipsis_text, pointer_area};
use crate::ui::icons::icon;

const CARD_RADIUS: f32 = 11.0;

#[derive(Clone, Copy)]
struct CardFlags {
    selected: bool,
    interactive: bool,
}

pub(super) fn board_card<'a>(
    app: &'a RelayApp,
    view: &WorkspaceView<'a>,
    task: &'a Task,
    m: &'static Messages,
    p: &Palette,
) -> Element<'a, Message> {
    let selected = app.selected_task_id() == Some(task.id.as_str());
    let dragging = app.board_dragging_task_id() == Some(task.id.as_str());
    let card = card_surface(
        app,
        view,
        task,
        m,
        p,
        CardFlags {
            selected,
            interactive: true,
        },
    );
    let faded: Element<'a, Message> = if dragging {
        let palette = *p;
        let veil = container(space())
            .width(Length::Fill)
            .height(Length::Fill)
            .style(move |_| container::Style {
                background: Some(Background::Color(Color {
                    a: 0.55,
                    ..palette.ink.c50
                })),
                border: Border::default().rounded(CARD_RADIUS),
                ..Default::default()
            });
        stack![card, veil].into()
    } else {
        card
    };
    let task_id = task.id.clone();
    let surface: Element<'a, Message> = pointer_area(faded, dragging, move |cursor, local, _| {
        Message::BoardCardPressed(task_id.clone(), cursor, local)
    });
    super::context_menu::task_context_trigger(&task.id, surface)
}

fn card_surface<'a>(
    app: &'a RelayApp,
    view: &WorkspaceView<'_>,
    task: &Task,
    m: &'static Messages,
    p: &Palette,
    flags: CardFlags,
) -> Element<'a, Message> {
    let CardFlags {
        selected,
        interactive,
    } = flags;
    let palette = *p;
    let wide = app.window_width() >= layout::COMPACT_MIN_WIDTH;
    let border_color = if selected && wide {
        palette.ink.c300
    } else {
        palette.ink.c200
    };
    let shadow = Shadow::default();

    let status: Element<'a, Message> = if interactive {
        let toggle_id = task.id.clone();
        iced_button(container(status_icon(task.done, task.priority, 16.0, p)).center(Length::Fill))
            .width(Length::Fixed(20.0))
            .height(Length::Fixed(20.0))
            .padding(0)
            .on_press(Message::ToggleTask(toggle_id))
            .style(move |_, _| iced::widget::button::Style {
                background: Some(Background::Color(Color::TRANSPARENT)),
                text_color: palette.ink.c950,
                border: Border::default().rounded(999.0),
                shadow: Shadow::default(),
                snap: true,
            })
            .into()
    } else {
        container(status_icon(task.done, task.priority, 16.0, p))
            .width(Length::Fixed(20.0))
            .height(Length::Fixed(20.0))
            .align_x(Horizontal::Center)
            .align_y(Vertical::Center)
            .into()
    };

    let title_color = if task.done {
        palette.ink.c700
    } else {
        palette.ink.c950
    };
    let title = text(task.title.clone())
        .size(12.5)
        .line_height(1.44)
        .font(theme::font(Weight::Medium))
        .color(title_color)
        .wrapping(Wrapping::WordOrGlyph);
    let title_row = row![status, title]
        .spacing(8.0)
        .align_y(Vertical::Top)
        .width(Length::Fill);

    let mut body: Vec<Element<'a, Message>> = vec![title_row.into()];
    if !task.description.is_empty() {
        let description = container(
            text(task.description.clone())
                .size(11.0)
                .line_height(1.45)
                .font(theme::font(Weight::Normal))
                .color(palette.ink.c700)
                .wrapping(Wrapping::WordOrGlyph),
        )
        .padding(Padding {
            top: 6.0,
            left: 28.0,
            ..Padding::ZERO
        })
        .width(Length::Fill)
        .max_height(38.0)
        .clip(true);
        body.push(description.into());
    }
    if let Some(meta) = meta_row(app, view, task, m, p) {
        body.push(meta);
    }

    container(column(body).width(Length::Fill))
        .width(Length::Fill)
        .padding(Padding {
            top: 10.0,
            bottom: 10.0,
            left: 12.0,
            right: 12.0,
        })
        .style(move |_| container::Style {
            background: Some(Background::Color(palette.background)),
            border: Border::default()
                .color(border_color)
                .width(1.0)
                .rounded(CARD_RADIUS),
            shadow,
            ..Default::default()
        })
        .into()
}

fn meta_row<'a>(
    app: &'a RelayApp,
    view: &WorkspaceView<'_>,
    task: &Task,
    m: &'static Messages,
    p: &Palette,
) -> Option<Element<'a, Message>> {
    let time = derive_task_row_time(
        task,
        view,
        &app.today,
        app.settings.locale,
        app.settings.date_format,
        app.settings.time_format,
    );
    let show_list = !view.is_specific_list_view;
    let show_time = view.active_sort_by != SortKey::Title && time.show;
    if !show_list && !show_time {
        return None;
    }

    let mut parts: Vec<Element<'a, Message>> = Vec::new();
    if show_list {
        let mut list_parts: Vec<Element<'a, Message>> = Vec::new();
        if let Some(list) = view.lists_by_id.get(task.list_id.as_str()) {
            list_parts.push(icon(list.icon.icon(), 12.0, p.ink.c700));
            list_parts.push(ellipsis_text(
                list.name.clone(),
                11.0,
                theme::font(Weight::Normal),
                p.ink.c700,
            ));
        } else {
            list_parts.push(ellipsis_text(
                m.common.uncategorized.to_owned(),
                11.0,
                theme::font(Weight::Normal),
                p.ink.c700,
            ));
        }
        parts.push(
            container(row(list_parts).spacing(4.0).align_y(Vertical::Center))
                .width(Length::Fill)
                .clip(true)
                .into(),
        );
    }
    if show_time {
        if !show_list {
            parts.push(space().width(Length::Fill).into());
        }
        let color = if time.prominent {
            p.ink.c950
        } else {
            p.ink.c700
        };
        parts.push(
            text(time.label)
                .size(11.0)
                .font(theme::font(if time.prominent {
                    Weight::Medium
                } else {
                    Weight::Normal
                }))
                .color(color)
                .wrapping(Wrapping::None)
                .into(),
        );
    }
    Some(
        container(
            row(parts)
                .spacing(8.0)
                .align_y(Vertical::Center)
                .width(Length::Fill),
        )
        .padding(Padding {
            top: 8.0,
            left: 28.0,
            ..Padding::ZERO
        })
        .width(Length::Fill)
        .into(),
    )
}
