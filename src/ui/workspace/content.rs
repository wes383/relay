//! Content card body: fixed list toolbar over a vertically scrolling task list.

use iced::widget::scrollable::Direction;
use iced::widget::{column, container, scrollable};
use iced::{Element, Length, Padding};

use super::board::board_body;
use super::calendar::calendar_body;
use super::task_list::task_list_body;
use super::toolbar::view_toolbar;
use crate::app::{Message, RelayApp};
use crate::logic::layout;
use crate::logic::workspace_data::ViewMode;
use crate::logic::workspace_view::WorkspaceView;
use crate::strings::messages;
use crate::theme::Palette;
use crate::ui::controls::{page_scrollbar, scrollable_style};

fn content_panel_calendar<'a>(
    app: &'a RelayApp,
    view: &WorkspaceView<'a>,
    p: &Palette,
) -> Element<'a, Message> {
    let m = messages(app.settings.locale);
    container(calendar_body(app, view, m, p))
        .width(Length::Fill)
        .height(Length::Fill)
        .into()
}

pub(super) fn content_padding(window_width: f32) -> Padding {
    let horizontal = if window_width >= layout::COMPACT_MIN_WIDTH {
        28.0
    } else if window_width >= layout::CARD_MIN_WIDTH {
        24.0
    } else {
        12.0
    };
    Padding {
        top: 20.0,
        bottom: 40.0,
        left: horizontal,
        right: horizontal,
    }
}

pub(super) fn content_panel<'a>(
    app: &'a RelayApp,
    view: &WorkspaceView<'a>,
    p: &Palette,
) -> Element<'a, Message> {
    let mode = view.effective_view_mode;
    if mode == ViewMode::Calendar {
        return content_panel_calendar(app, view, p);
    }
    let m = messages(app.settings.locale);
    let toolbar = view_toolbar(app, view, p);
    let board_mode = mode == ViewMode::Board;
    let body = if board_mode {
        board_body(app, view, m, p)
    } else {
        task_list_body(app, view, m, p)
    };
    if super::task_list::is_empty_view(view) {
        let padding = content_padding(app.window_width());
        let empty_padding = Padding {
            bottom: padding.left,
            ..padding
        };
        let body_container = container(body)
            .width(Length::Fill)
            .height(Length::Fill)
            .padding(empty_padding);
        return column![
            container(toolbar)
                .width(Length::Fill)
                .height(Length::Shrink),
            body_container
        ]
        .width(Length::Fill)
        .height(Length::Fill)
        .into();
    }
    if board_mode {
        return column![
            container(toolbar)
                .width(Length::Fill)
                .height(Length::Shrink),
            container(body).width(Length::Fill).height(Length::Fill),
        ]
        .width(Length::Fill)
        .height(Length::Fill)
        .into();
    }
    let scroll_content = container(body)
        .width(Length::Fill)
        .padding(content_padding(app.window_width()));
    let scroll = scrollable(scroll_content)
        .direction(Direction::Vertical(page_scrollbar()))
        .width(Length::Fill)
        .height(Length::Fill)
        .style(scrollable_style(*p));
    let mut sections: Vec<Element<'a, Message>> = vec![
        container(toolbar)
            .width(Length::Fill)
            .height(Length::Shrink)
            .into(),
    ];
    if let Some(batch) = super::batch_bar::batch_bar(app, m, p) {
        sections.push(batch);
    }
    sections.push(
        container(scroll)
            .width(Length::Fill)
            .height(Length::Fill)
            .padding(Padding {
                top: 2.0,
                bottom: 2.0,
                ..Padding::ZERO
            })
            .into(),
    );
    column(sections)
        .width(Length::Fill)
        .height(Length::Fill)
        .into()
}
