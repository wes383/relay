//! Canvas painting for the board drag preview card.

use iced::advanced::text as iced_text;
use iced::alignment::Vertical;
use iced::border::Radius;
use iced::font::Weight;
use iced::widget::canvas::{self, Frame, Geometry, Path, Stroke, Text as CanvasText};
use iced::{Color, Point, Rectangle, Size, Theme, Vector};

use super::board_preview::{PREVIEW_MARGIN_TOP, PREVIEW_MARGIN_X, PreviewCard};
use crate::app::Message;
use crate::theme;

const CARD_RADIUS: f32 = 11.0;
const CARD_PAD_X: f32 = 12.0;
const CARD_PAD_Y: f32 = 10.0;
const TITLE_ROW_HEIGHT: f32 = 20.0;
const CONTENT_INSET: f32 = 28.0;
const DESC_TOP: f32 = 6.0;
const DESC_LINE_HEIGHT: f32 = 16.0;
const META_TOP: f32 = 8.0;
const PREVIEW_TILT_DEGREES: f32 = 1.5;
const AMBIENT_SHADOW_LAYERS: usize = 40;
const CONTACT_SHADOW_LAYERS: usize = 20;

impl PreviewCard {
    fn draw_shadow(&self, frame: &mut Frame) {
        let (ambient_peak, contact_peak) = if self.palette.dark {
            (0.34, 0.14)
        } else {
            (0.22, 0.085)
        };
        draw_soft_shadow(
            frame,
            self.width,
            self.card_height,
            12.0,
            12.0,
            18.0,
            ambient_peak,
            AMBIENT_SHADOW_LAYERS,
        );
        draw_soft_shadow(
            frame,
            self.width,
            self.card_height,
            4.0,
            3.0,
            6.0,
            contact_peak,
            CONTACT_SHADOW_LAYERS,
        );
    }

    fn draw_card(&self, frame: &mut Frame) {
        let origin = Point::new(PREVIEW_MARGIN_X, PREVIEW_MARGIN_TOP);
        let path = Path::rounded_rectangle(
            Point::new(origin.x + 0.5, origin.y + 0.5),
            Size::new(self.width - 1.0, self.card_height - 1.0),
            Radius::from(CARD_RADIUS - 0.5),
        );
        frame.fill(&path, self.palette.background);
        frame.stroke(
            &path,
            Stroke::default()
                .with_color(self.palette.ink.c300)
                .with_width(1.0),
        );
    }

    fn draw_content(&self, frame: &mut Frame) {
        let origin = Point::new(PREVIEW_MARGIN_X, PREVIEW_MARGIN_TOP);
        let content_left = origin.x + CARD_PAD_X;
        let content_top = origin.y + CARD_PAD_Y;
        let text_x = content_left + CONTENT_INSET;

        self.draw_status(frame, Point::new(content_left + 8.0, content_top + 10.0));
        let title_color = if self.done {
            self.palette.ink.c700
        } else {
            self.palette.ink.c950
        };
        draw_text(
            frame,
            &self.title,
            Point::new(text_x, content_top + 1.0),
            12.5,
            1.44,
            Weight::Medium,
            title_color,
            iced_text::Alignment::Left,
            self.width,
        );

        let mut cursor_y = content_top + TITLE_ROW_HEIGHT;
        if !self.description.is_empty() {
            cursor_y += DESC_TOP;
            for line in &self.description {
                draw_text(
                    frame,
                    line,
                    Point::new(text_x, cursor_y),
                    11.0,
                    1.45,
                    Weight::Normal,
                    self.palette.ink.c700,
                    iced_text::Alignment::Left,
                    self.width,
                );
                cursor_y += DESC_LINE_HEIGHT;
            }
        }
        if self.meta_left.is_some() || self.meta_right.is_some() {
            cursor_y += META_TOP;
            if let Some(left) = &self.meta_left {
                draw_text(
                    frame,
                    left,
                    Point::new(text_x, cursor_y),
                    11.0,
                    1.35,
                    Weight::Normal,
                    self.palette.ink.c700,
                    iced_text::Alignment::Left,
                    self.width,
                );
            }
            if let Some(right) = &self.meta_right {
                draw_text(
                    frame,
                    &right.text,
                    Point::new(origin.x + self.width - CARD_PAD_X, cursor_y),
                    11.0,
                    1.35,
                    if right.prominent {
                        Weight::Medium
                    } else {
                        Weight::Normal
                    },
                    right.color,
                    iced_text::Alignment::Right,
                    self.width,
                );
            }
        }
    }

    fn draw_status(&self, frame: &mut Frame, center: Point) {
        if self.done {
            frame.fill(&Path::circle(center, 7.5), self.palette.ink.c950);
            let unit = 16.0 / 18.0;
            let check = Path::new(|path| {
                path.move_to(Point::new(center.x - 3.7 * unit, center.y + 0.1 * unit));
                path.line_to(Point::new(center.x - 1.0 * unit, center.y + 2.7 * unit));
                path.line_to(Point::new(center.x + 4.0 * unit, center.y - 2.6 * unit));
            });
            frame.stroke(
                &check,
                Stroke::default()
                    .with_color(self.palette.white)
                    .with_width(2.1 * unit)
                    .with_line_cap(canvas::LineCap::Round)
                    .with_line_join(canvas::LineJoin::Round),
            );
        } else {
            frame.stroke(
                &Path::circle(center, 7.5),
                Stroke::default()
                    .with_color(self.ring_color)
                    .with_width(1.6),
            );
        }
    }
}

impl canvas::Program<Message> for PreviewCard {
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
        let origin = Point::new(PREVIEW_MARGIN_X, PREVIEW_MARGIN_TOP);
        let center = Point::new(
            origin.x + self.width / 2.0,
            origin.y + self.card_height / 2.0,
        );
        frame.with_save(|frame| {
            frame.translate(Vector::new(center.x, center.y));
            frame.rotate(PREVIEW_TILT_DEGREES.to_radians());
            frame.translate(Vector::new(-center.x, -center.y));
            self.draw_shadow(frame);
            self.draw_card(frame);
            self.draw_content(frame);
        });
        vec![frame.into_geometry()]
    }
}

#[allow(clippy::too_many_arguments)]
fn draw_soft_shadow(
    frame: &mut Frame,
    width: f32,
    height: f32,
    spread: f32,
    offset_y: f32,
    blur_extent: f32,
    peak: f32,
    layers: usize,
) {
    let origin = Point::new(PREVIEW_MARGIN_X, PREVIEW_MARGIN_TOP);
    let total = layers as f32;
    for index in 1..=layers {
        let step = index as f32 / total;
        let previous = 1.0 - (index as f32 - 1.0) / total;
        let current = 1.0 - step;
        let alpha = peak * (previous * previous - current * current);
        let expand = blur_extent * step;
        let inset = spread - expand;
        let path = Path::rounded_rectangle(
            Point::new(origin.x + inset, origin.y + offset_y + inset),
            Size::new(width - 2.0 * inset, height - 2.0 * inset),
            Radius::from((CARD_RADIUS - inset).max(0.0)),
        );
        frame.fill(&path, theme::shadow::shadow_ink(alpha));
    }
}

#[allow(clippy::too_many_arguments)]
fn draw_text(
    frame: &mut Frame,
    content: &str,
    position: Point,
    size: f32,
    line_height: f32,
    weight: Weight,
    color: Color,
    align_x: iced_text::Alignment,
    max_width: f32,
) {
    frame.fill_text(CanvasText {
        content: content.to_owned(),
        position,
        max_width,
        color,
        size: iced::Pixels(size),
        line_height: line_height.into(),
        font: theme::font(weight),
        align_x,
        align_y: Vertical::Top,
        shaping: iced_text::Shaping::default(),
    });
}
