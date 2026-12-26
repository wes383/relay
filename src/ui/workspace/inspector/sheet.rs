//! Task detail side sheet for widths below the docked inspector breakpoint.

use iced::alignment::{Horizontal, Vertical};
use iced::widget::{container, opaque, row, space, stack};
use iced::{Background, Element, Length, Vector};

use super::inspector_content;
use crate::app::{Message, RelayApp};
use crate::logic::animation::sheet_slide_offset;
use crate::logic::workspace_view::WorkspaceView;
use crate::theme::Palette;
use crate::ui::controls::translate;
use crate::ui::overlay::backdrop_with_opacity;

const SHEET_WIDTH: f32 = 360.0;

pub(crate) fn task_sheet_layer<'a>(
    app: &'a RelayApp,
    view: &WorkspaceView<'a>,
    p: &Palette,
) -> Option<Element<'a, Message>> {
    if !app.task_sheet_open()
        && app.task_sheet_progress() <= 0.001
        && app.task_sheet_backdrop() <= 0.001
    {
        return None;
    }
    let palette = *p;
    let (content, close_message) = if app.calendar_day_sheet() {
        (
            super::super::calendar::calendar_day_panel_content(app, view, p),
            Message::CalendarDayPanelClose,
        )
    } else {
        (inspector_content(app, p), Message::InspectorClose)
    };
    let divider = container(space())
        .width(Length::Fixed(1.0))
        .height(Length::Fill)
        .style(move |_| container::Style {
            background: Some(Background::Color(palette.ink.c200)),
            ..Default::default()
        });
    let panel = container(
        row![
            divider,
            container(content).width(Length::Fill).height(Length::Fill)
        ]
        .width(Length::Fill)
        .height(Length::Fill),
    )
    .width(Length::Fill)
    .max_width(SHEET_WIDTH)
    .height(Length::Fill)
    .style(move |_| container::Style {
        text_color: Some(palette.popover_foreground),
        background: Some(Background::Color(palette.background)),
        shadow: crate::theme::shadow::side_sheet(palette.dark),
        ..Default::default()
    });
    let slide_x = sheet_slide_offset(app.task_sheet_progress(), false, SHEET_WIDTH);
    let panel = translate(opaque(panel), Vector::new(slide_x, 0.0));
    let outer = container(panel)
        .width(Length::Fill)
        .height(Length::Fill)
        .align_x(Horizontal::Right)
        .align_y(Vertical::Top);
    Some(
        stack![
            backdrop_with_opacity(Some(close_message), p, app.task_sheet_backdrop()),
            outer
        ]
        .width(Length::Fill)
        .height(Length::Fill)
        .into(),
    )
}
