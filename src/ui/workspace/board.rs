//! Board view: horizontally scrolling grouped columns and floating drag preview.

use iced::alignment::{Horizontal, Vertical};
use iced::font::Weight;
use iced::widget::scrollable::Direction;
use iced::widget::{column, container, mouse_area, row, scrollable, space, text};
use iced::{Background, Border, Element, Length, Padding};

use super::board_card::board_card;
use super::board_preview::{
    PREVIEW_MARGIN_TOP, PREVIEW_MARGIN_X, preview_canvas_size, preview_card,
};
use super::list_actions::empty_state;
use crate::app::{Message, RelayApp};
use crate::logic::layout;
use crate::logic::workspace_view::{TaskGroupView, WorkspaceView};
use crate::strings::{Messages, messages};
use crate::theme::{self, Palette};
use crate::ui::controls::{page_scrollbar, scrollable_style, scrollbar};

pub(super) fn board_body<'a>(
    app: &'a RelayApp,
    view: &WorkspaceView<'_>,
    m: &'static Messages,
    p: &Palette,
) -> Element<'a, Message> {
    if view.groups.is_empty() {
        return empty_state(m, p);
    }
    let column_width = layout::board_column_width(app.window_width());
    let rail = layout::board_rail_padding(app.window_width());
    let columns: Vec<Element<'a, Message>> = view
        .groups
        .iter()
        .map(|group| board_column(app, view, group, column_width, m, p))
        .collect();
    let content = row![
        space().width(Length::Fixed(rail)),
        row(columns)
            .spacing(12.0)
            .height(Length::Fill)
            .align_y(Vertical::Top),
        space().width(Length::Fixed(rail)),
    ]
    .height(Length::Fill)
    .align_y(Vertical::Top);
    let scroll = scrollable(content)
        .direction(Direction::Horizontal(page_scrollbar()))
        .width(Length::Fill)
        .height(Length::Fill)
        .style(scrollable_style(*p));
    container(scroll)
        .width(Length::Fill)
        .height(Length::Fill)
        .padding(Padding {
            top: 16.0,
            bottom: 16.0,
            ..Padding::ZERO
        })
        .into()
}

fn board_column<'a>(
    app: &'a RelayApp,
    view: &WorkspaceView<'_>,
    group: &TaskGroupView<'_>,
    column_width: f32,
    m: &'static Messages,
    p: &Palette,
) -> Element<'a, Message> {
    let palette = *p;
    let is_over = app.board_hover_group_id() == Some(group.id.as_str());
    let header = container(
        row![
            text(group.label.clone())
                .size(12.5)
                .font(theme::font(Weight::Medium))
                .color(palette.ink.c900)
                .wrapping(iced::widget::text::Wrapping::None),
            text(group.tasks.len().to_string())
                .size(10.5)
                .font(theme::font(Weight::Normal))
                .color(palette.ink.c700),
        ]
        .spacing(8.0)
        .align_y(Vertical::Center),
    )
    .padding(Padding {
        top: 4.0,
        bottom: 10.0,
        left: 4.0,
        right: 4.0,
    })
    .width(Length::Fill);

    let body: Element<'a, Message> = if group.tasks.is_empty() {
        container(
            text(m.task_list.board_empty)
                .size(11.5)
                .font(theme::font(Weight::Normal))
                .color(palette.ink.c700),
        )
        .padding(Padding {
            top: 20.0,
            bottom: 20.0,
            left: 4.0,
            right: 4.0,
        })
        .width(Length::Fill)
        .into()
    } else {
        let cards: Vec<Element<'a, Message>> = group
            .tasks
            .iter()
            .map(|task| board_card(app, view, task, m, p))
            .collect();
        let list = container(column(cards).spacing(8.0).width(Length::Fill)).padding(Padding {
            left: 4.0,
            right: 2.0,
            ..Padding::ZERO
        });
        scrollable(list)
            .direction(Direction::Vertical(scrollbar()))
            .width(Length::Fill)
            .height(Length::Fill)
            .style(scrollable_style(palette))
            .into()
    };

    let section = container(
        column![header, body]
            .width(Length::Fill)
            .height(Length::Fill),
    )
    .width(Length::Fixed(column_width))
    .height(Length::Fill)
    .padding(Padding {
        top: 10.0,
        bottom: 10.0,
        left: 8.0,
        right: 8.0,
    })
    .style(move |_| container::Style {
        background: Some(Background::Color(if is_over {
            palette.ink.c150
        } else {
            palette.ink.c50
        })),
        border: Border::default()
            .color(if is_over {
                palette.ink.c300
            } else {
                palette.line_subtle
            })
            .width(1.0)
            .rounded(14.0),
        ..Default::default()
    });
    mouse_area(section)
        .on_enter(Message::BoardGroupEnter(group.id.clone()))
        .on_exit(Message::BoardGroupExit(group.id.clone()))
        .into()
}

pub(super) fn drag_preview_layer<'a>(
    app: &'a RelayApp,
    view: &WorkspaceView<'_>,
    p: &Palette,
) -> Option<Element<'a, Message>> {
    let (task_id, cursor, offset) = app.board_drag_preview()?;
    let task = view
        .groups
        .iter()
        .flat_map(|group| group.tasks.iter().copied())
        .find(|task| task.id == task_id)?;
    let m = messages(app.settings.locale);
    let width = layout::board_card_width(app.window_width());
    let preview = preview_card(app, view, task, m, p, width);
    let (canvas_w, canvas_h) = preview_canvas_size(app, view, task, m, p, width);
    // Pointer positions are window-space, while this layer starts below the
    // custom title bar; convert so the card stays anchored to the grab point.
    let (layer_x, layer_y) = crate::logic::titlebar::workspace_layer_point(cursor.x, cursor.y);
    let origin = crate::logic::drag::clamp_preview_origin(
        crate::logic::drag::Point2::new(
            layer_x - offset.x - PREVIEW_MARGIN_X,
            layer_y - offset.y - PREVIEW_MARGIN_TOP,
        ),
        crate::logic::drag::Point2::new(canvas_w, canvas_h),
        crate::logic::drag::Point2::new(
            app.window_width(),
            crate::logic::titlebar::workspace_layer_height(app.window_height()),
        ),
    );
    let (x, y) = (origin.x, origin.y);
    let layer = container(
        column![
            space().height(Length::Fixed(y)),
            row![space().width(Length::Fixed(x)), preview].width(Length::Fill),
        ]
        .width(Length::Fill)
        .height(Length::Fill),
    )
    .width(Length::Fill)
    .height(Length::Fill)
    .align_x(Horizontal::Left)
    .align_y(Vertical::Top);
    Some(layer.into())
}
