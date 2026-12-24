//! Task completion / priority status glyphs.

use iced::alignment::{Horizontal, Vertical};
use iced::widget::canvas::{self, Canvas, Frame, Geometry, Path, Stroke};
use iced::widget::{container, space};
use iced::{Background, Border, Element, Length, Point, Rectangle, Theme};

use crate::app::Message;
use crate::logic::workspace_data::TaskPriority;
use crate::theme::Palette;

struct DoneCheck {
    size: f32,
    color: iced::Color,
}

impl canvas::Program<Message> for DoneCheck {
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
        let center = frame.center();
        let unit = self.size / 18.0;
        let check = Path::new(|path| {
            path.move_to(Point::new(center.x - 3.7 * unit, center.y + 0.1 * unit));
            path.line_to(Point::new(center.x - 1.0 * unit, center.y + 2.7 * unit));
            path.line_to(Point::new(center.x + 4.0 * unit, center.y - 2.6 * unit));
        });
        frame.stroke(
            &check,
            Stroke::default()
                .with_color(self.color)
                .with_width(2.1 * unit)
                .with_line_cap(canvas::LineCap::Round)
                .with_line_join(canvas::LineJoin::Round),
        );
        vec![frame.into_geometry()]
    }
}

fn priority_ring_color(priority: TaskPriority, p: &Palette) -> iced::Color {
    match priority {
        TaskPriority::P1 => p.p1,
        TaskPriority::P2 => p.p2,
        TaskPriority::P3 => p.p3,
        TaskPriority::P4 => p.ink.c500,
    }
}

fn status_box<'a>(
    size: f32,
    inner: Element<'a, Message>,
    style: impl Fn(&Theme) -> container::Style + 'a,
) -> Element<'a, Message> {
    let box_size = (size - 1.0).max(1.0);
    container(
        container(inner)
            .width(Length::Fixed(box_size))
            .height(Length::Fixed(box_size))
            .align_x(Horizontal::Center)
            .align_y(Vertical::Center)
            .style(style),
    )
    .width(Length::Fixed(size))
    .height(Length::Fixed(size))
    .align_x(Horizontal::Center)
    .align_y(Vertical::Center)
    .into()
}

pub(super) fn status_icon<'a>(
    done: bool,
    priority: TaskPriority,
    size: f32,
    p: &Palette,
) -> Element<'a, Message> {
    let box_size = (size - 1.0).max(1.0);
    let palette = *p;
    if done {
        let check = Canvas::new(DoneCheck {
            size,
            color: palette.white,
        });
        return status_box(size, check.into(), move |_| container::Style {
            background: Some(Background::Color(palette.ink.c950)),
            border: Border::default().rounded(box_size / 2.0),
            ..Default::default()
        });
    }

    // A rounded container border is drawn by the quad shader, which keeps the thin
    // ring smooth; a tiny canvas stroke tessellates into visible jagged edges.
    let color = priority_ring_color(priority, p);
    status_box(size, space().into(), move |_| container::Style {
        border: Border::default()
            .color(color)
            .width(1.6)
            .rounded(box_size / 2.0),
        ..Default::default()
    })
}
