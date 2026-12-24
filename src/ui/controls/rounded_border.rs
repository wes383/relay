//! Top-layer rounded frame: masks content corners and strokes the border.

use iced::border::Radius;
use iced::widget::canvas::{self, Canvas, Frame, Geometry, Path, Stroke};
use iced::{Color, Element, Length, Point, Rectangle, Renderer, Size, Theme};

struct RoundedBorderOverlay {
    radius: f32,
    border: Color,
    outer: Color,
}

pub fn rounded_border_overlay<'a>(
    radius: f32,
    border: Color,
    outer: Color,
) -> Element<'a, crate::app::Message> {
    Canvas::new(RoundedBorderOverlay {
        radius,
        border,
        outer,
    })
    .width(Length::Fill)
    .height(Length::Fill)
    .into()
}

impl canvas::Program<crate::app::Message> for RoundedBorderOverlay {
    type State = ();

    fn draw(
        &self,
        _state: &(),
        renderer: &Renderer,
        _theme: &Theme,
        bounds: Rectangle,
        _cursor: iced::mouse::Cursor,
    ) -> Vec<Geometry> {
        let mut frame = Frame::new(renderer, bounds.size());
        if bounds.width <= 0.0 || bounds.height <= 0.0 {
            return vec![frame.into_geometry()];
        }
        let radius = self.radius.min(bounds.width / 2.0).min(bounds.height / 2.0);
        let corners = [
            (0.0, 0.0, 1.0, 1.0),
            (bounds.width, 0.0, -1.0, 1.0),
            (0.0, bounds.height, 1.0, -1.0),
            (bounds.width, bounds.height, -1.0, -1.0),
        ];
        for (corner_x, corner_y, sx, sy) in corners {
            let wedge = Path::new(|path| {
                path.move_to(Point::new(corner_x, corner_y));
                path.line_to(Point::new(corner_x + sx * radius, corner_y));
                let steps = 12;
                for step in 1..steps {
                    let theta = step as f32 / steps as f32 * std::f32::consts::FRAC_PI_2;
                    path.line_to(Point::new(
                        corner_x + sx * radius - sx * radius * theta.sin(),
                        corner_y + sy * radius - sy * radius * theta.cos(),
                    ));
                }
                path.line_to(Point::new(corner_x, corner_y + sy * radius));
                path.close();
            });
            frame.fill(&wedge, self.outer);
        }
        let inset = 0.5;
        let frame_path = Path::rounded_rectangle(
            Point::new(inset, inset),
            Size::new(
                (bounds.width - inset * 2.0).max(0.0),
                (bounds.height - inset * 2.0).max(0.0),
            ),
            Radius::from((radius - inset).max(0.0)),
        );
        frame.stroke(
            &frame_path,
            Stroke::default().with_color(self.border).with_width(1.0),
        );
        vec![frame.into_geometry()]
    }
}
