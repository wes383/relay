//! Canvas paint helpers for the calendar drag preview card.

use iced::advanced::text as iced_text;
use iced::alignment::Vertical;
use iced::border::Radius;
use iced::font::Weight;
use iced::widget::canvas::{Frame, Path, Text as CanvasText};
use iced::{Color, Point, Size};

use super::preview::{CARD_HEIGHT, MARGIN_TOP, MARGIN_X};
use crate::theme;
pub(super) fn draw_soft_shadow(
    frame: &mut Frame,
    card_width: f32,
    spread: f32,
    offset_y: f32,
    blur_extent: f32,
    peak: f32,
    layers: usize,
) {
    let origin = Point::new(MARGIN_X, MARGIN_TOP);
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
            Size::new(card_width - 2.0 * inset, CARD_HEIGHT - 2.0 * inset),
            Radius::from((10.0 - inset).max(0.0)),
        );
        frame.fill(&path, theme::shadow::shadow_ink(alpha));
    }
}

#[allow(clippy::too_many_arguments)]
pub(super) fn draw_text(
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
