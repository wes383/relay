//! List view add-task rows and empty states.

use iced::alignment::{Horizontal, Vertical};
use iced::border::Radius;
use iced::font::Weight;
use iced::widget::canvas::{self, Canvas, Frame, Geometry, LineDash, Path, Stroke, Style};
use iced::widget::{button as iced_button, column, container, row, stack, text};
use iced::{Background, Border, Color, Element, Length, Padding, Point, Rectangle, Size, Theme};

use crate::app::Message;
use crate::strings::Messages;
use crate::theme::{self, Palette};
use crate::ui::icons::{Icon, icon};

pub(super) fn new_task_row<'a>(m: &'static Messages, p: &Palette) -> Element<'a, Message> {
    let palette = *p;
    let content = container(
        row![
            icon(Icon::Plus, 18.0, palette.ink.c500),
            text(m.common.new_task)
                .size(12.5)
                .font(theme::font(Weight::Normal))
                .color(palette.ink.c700),
        ]
        .spacing(12.0)
        .align_y(Vertical::Center),
    )
    .padding(Padding {
        left: 12.0,
        right: 12.0,
        ..Padding::ZERO
    })
    .center_y(Length::Fill);
    iced_button(content)
        .width(Length::Fill)
        .height(Length::Fixed(36.0))
        .padding(0)
        .on_press(Message::StartNewTaskForView)
        .style(move |_, status| {
            let hovered = matches!(
                status,
                iced::widget::button::Status::Hovered | iced::widget::button::Status::Pressed
            );
            iced::widget::button::Style {
                background: hovered.then_some(Background::Color(palette.canvas)),
                text_color: palette.ink.c700,
                border: Border::default().rounded(10.0),
                shadow: iced::Shadow::default(),
                snap: true,
            }
        })
        .into()
}

pub(super) fn empty_state<'a>(m: &'static Messages, p: &Palette) -> Element<'a, Message> {
    let button = new_task_button(m, p);
    let body = column![
        icon(Icon::ListChecks, 20.0, p.ink.c400),
        text(m.task_list.empty_title)
            .size(12.5)
            .font(theme::font(Weight::Normal))
            .color(p.ink.c700),
        container(button).padding(Padding {
            top: 4.0,
            ..Padding::ZERO
        }),
    ]
    .spacing(10.0)
    .align_x(Horizontal::Center);
    empty_card(body, p)
}

pub(super) fn completed_empty_state<'a>(m: &'static Messages, p: &Palette) -> Element<'a, Message> {
    let body = column![
        icon(Icon::CircleCheck, 20.0, p.ink.c400),
        text(m.task_list.completed_empty_title)
            .size(12.5)
            .font(theme::font(Weight::Normal))
            .color(p.ink.c700),
        text(m.task_list.completed_empty_desc)
            .size(11.0)
            .font(theme::font(Weight::Normal))
            .color(p.ink.c700),
    ]
    .spacing(8.0)
    .align_x(Horizontal::Center);
    empty_card(body, p)
}

const EMPTY_CARD_RADIUS: f32 = 14.0;
const EMPTY_CARD_DASH: &[f32] = &[3.0, 3.0];

struct DashedCard {
    background: Color,
    border: Color,
}

impl canvas::Program<Message> for DashedCard {
    type State = ();

    fn draw(
        &self,
        _state: &(),
        renderer: &iced::Renderer,
        _theme: &Theme,
        bounds: Rectangle,
        _cursor: iced::mouse::Cursor,
    ) -> Vec<Geometry> {
        let mut frame = Frame::new(renderer, bounds.size());
        let size = bounds.size();
        if size.width > 1.0 && size.height > 1.0 {
            let radius = Radius::from(EMPTY_CARD_RADIUS - 0.5);
            let path = Path::rounded_rectangle(
                Point::new(0.5, 0.5),
                Size::new(size.width - 1.0, size.height - 1.0),
                radius,
            );
            frame.fill(&path, self.background);
            frame.stroke(
                &path,
                Stroke {
                    style: Style::Solid(self.border),
                    width: 1.0,
                    line_dash: LineDash {
                        segments: EMPTY_CARD_DASH,
                        offset: 0,
                    },
                    ..Stroke::default()
                },
            );
        }
        vec![frame.into_geometry()]
    }
}

fn empty_card<'a>(body: iced::widget::Column<'a, Message>, p: &Palette) -> Element<'a, Message> {
    let background = Canvas::new(DashedCard {
        background: p.ink.c50,
        border: p.ink.c200,
    })
    .width(Length::Fill)
    .height(Length::Fill);
    let content = container(body)
        .width(Length::Fill)
        .height(Length::Fill)
        .padding(Padding {
            top: 64.0,
            bottom: 64.0,
            left: 24.0,
            right: 24.0,
        })
        .center_x(Length::Fill)
        .center_y(Length::Fill);
    stack![background, content]
        .width(Length::Fill)
        .height(Length::Fill)
        .into()
}

fn new_task_button<'a>(m: &'static Messages, p: &Palette) -> Element<'a, Message> {
    let palette = *p;
    let content = container(
        row![
            icon(Icon::Plus, 14.0, palette.ink.c900),
            text(m.common.new_task)
                .size(11.5)
                .font(theme::font(Weight::Medium))
                .color(palette.ink.c900),
        ]
        .spacing(6.0)
        .align_y(Vertical::Center),
    )
    .padding(Padding {
        left: 12.0,
        right: 12.0,
        ..Padding::ZERO
    })
    .center_y(Length::Fill);
    iced_button(content)
        .height(Length::Fixed(32.0))
        .padding(0)
        .on_press(Message::StartNewTaskForView)
        .style(move |_, status| {
            let hovered = matches!(
                status,
                iced::widget::button::Status::Hovered | iced::widget::button::Status::Pressed
            );
            iced::widget::button::Style {
                background: Some(Background::Color(if hovered {
                    palette.ink.c50
                } else {
                    palette.white
                })),
                text_color: palette.ink.c900,
                border: Border::default()
                    .color(if hovered {
                        palette.ink.c300
                    } else {
                        palette.ink.c250
                    })
                    .width(1.0)
                    .rounded(9.0),
                shadow: iced::Shadow::default(),
                snap: true,
            }
        })
        .into()
}
