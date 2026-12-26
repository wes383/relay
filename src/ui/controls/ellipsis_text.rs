//! Single-line text widget that truncates with a trailing ellipsis when it overflows.

use std::borrow::Cow;

use iced::advanced::text as iced_text;
use iced::advanced::widget::{self, Widget, tree};
use iced::advanced::{Layout, layout, renderer};
use iced::alignment::Vertical;
use iced::{Color, Element, Font, Length, Pixels, Rectangle, Size, Theme};

type PaintParagraph = <iced::Renderer as iced_text::Renderer>::Paragraph;

const ELLIPSIS: &str = "…";
const MEASURE_BOUND: f32 = 100_000.0;

#[derive(Debug, Default)]
struct State {
    source: String,
    max_width: f32,
    display: String,
    text_size: Size,
    paragraph: PaintParagraph,
    ready: bool,
}

pub struct EllipsisText<'a> {
    content: Cow<'a, str>,
    size: f32,
    font: Font,
    color: Color,
}

pub fn ellipsis_text<'a, Message: 'a>(
    content: impl Into<Cow<'a, str>>,
    size: f32,
    font: Font,
    color: Color,
) -> Element<'a, Message> {
    Element::new(EllipsisText {
        content: single_line(content.into()),
        size,
        font,
        color,
    })
}

fn is_flattened_break(ch: char) -> bool {
    matches!(
        ch,
        '\n' | '\r' | '\t' | '\u{000B}' | '\u{000C}' | '\u{2028}' | '\u{2029}'
    )
}

/// Measures the single-line width of `content` with the same text settings the
/// ellipsis widget uses, for layout helpers that need exact label widths.
pub(crate) fn measure_width(content: &str, size: f32, font: Font) -> f32 {
    measure(content, size, font).width
}

/// Flattens line breaks and tabs into single spaces so the widget always lays out on one line.
/// Text without flattened breaks is returned borrowed without allocating.
fn single_line(content: Cow<'_, str>) -> Cow<'_, str> {
    if !content.contains(is_flattened_break) {
        return content;
    }
    let mut result = String::with_capacity(content.len());
    let mut pending_space = false;
    for ch in content.chars() {
        if is_flattened_break(ch) {
            pending_space = !result.is_empty();
        } else {
            if pending_space {
                result.push(' ');
                pending_space = false;
            }
            result.push(ch);
        }
    }
    Cow::Owned(result)
}

fn measure(content: &str, size: f32, font: Font) -> Size {
    let paragraph = <PaintParagraph as iced_text::Paragraph>::with_text(iced_text::Text {
        content,
        bounds: Size::new(MEASURE_BOUND, MEASURE_BOUND),
        size: Pixels(size),
        line_height: iced_text::LineHeight::default(),
        font,
        align_x: iced_text::Alignment::Default,
        align_y: Vertical::Top,
        shaping: iced_text::Shaping::default(),
        wrapping: iced_text::Wrapping::None,
    });
    iced_text::Paragraph::min_bounds(&paragraph)
}

/// Returns `content` unchanged if it fits, otherwise the longest prefix plus `…`
/// that fits `max_width` according to `measure`.
fn truncate_to_width(content: &str, max_width: f32, measure: impl Fn(&str) -> f32) -> String {
    if !max_width.is_finite() || measure(content) <= max_width {
        return content.to_owned();
    }
    if measure(ELLIPSIS) > max_width {
        return String::new();
    }
    // Probe byte slices of the original string and reuse two buffers so binary
    // search steps allocate no intermediate Strings.
    let mut boundaries: Vec<usize> = content.char_indices().map(|(index, _)| index).collect();
    boundaries.push(content.len());
    let mut low = 0usize;
    let mut high = boundaries.len() - 1;
    let mut best = ELLIPSIS.to_owned();
    let mut candidate = String::new();
    while low < high {
        let mid = (low + high).div_ceil(2);
        let trimmed = content[..boundaries[mid]].trim_end();
        candidate.clear();
        candidate.push_str(trimmed);
        candidate.push_str(ELLIPSIS);
        if measure(&candidate) <= max_width {
            low = mid;
            best.clear();
            best.push_str(trimmed);
            best.push_str(ELLIPSIS);
        } else {
            high = mid - 1;
        }
    }
    best
}

impl<Message> Widget<Message, Theme, iced::Renderer> for EllipsisText<'_> {
    fn tag(&self) -> tree::Tag {
        tree::Tag::of::<State>()
    }

    fn state(&self) -> tree::State {
        tree::State::new(State::default())
    }

    fn size(&self) -> Size<Length> {
        Size {
            width: Length::Fill,
            height: Length::Shrink,
        }
    }

    fn layout(
        &mut self,
        tree: &mut widget::Tree,
        _renderer: &iced::Renderer,
        limits: &layout::Limits,
    ) -> layout::Node {
        let max_width = limits.max().width;
        let state = tree.state.downcast_mut::<State>();
        let width_changed = (state.max_width - max_width).abs() >= 0.01;
        if !state.ready || state.source.as_str() != self.content.as_ref() || width_changed {
            let display = truncate_to_width(&self.content, max_width, |text| {
                measure(text, self.size, self.font).width
            });
            let text_size = measure(&display, self.size, self.font);
            let width = if max_width.is_finite() {
                max_width
            } else {
                text_size.width
            };
            let height = text_size.height.min(limits.max().height);
            state.paragraph =
                <PaintParagraph as iced_text::Paragraph>::with_text(iced_text::Text {
                    content: &display,
                    bounds: Size::new(width, height),
                    size: Pixels(self.size),
                    line_height: iced_text::LineHeight::default(),
                    font: self.font,
                    align_x: iced_text::Alignment::Default,
                    align_y: Vertical::Top,
                    shaping: iced_text::Shaping::default(),
                    wrapping: iced_text::Wrapping::None,
                });
            state.text_size = text_size;
            state.display = display;
            state.source.clear();
            state.source.push_str(&self.content);
            state.max_width = max_width;
            state.ready = true;
        }

        let width = if max_width.is_finite() {
            max_width
        } else {
            state.text_size.width
        };
        let height = state.text_size.height.min(limits.max().height);
        layout::Node::new(Size::new(width, height))
    }

    fn draw(
        &self,
        tree: &tree::Tree,
        renderer: &mut iced::Renderer,
        _theme: &Theme,
        _style: &renderer::Style,
        layout: Layout<'_>,
        _cursor: iced::mouse::Cursor,
        viewport: &Rectangle,
    ) {
        let state = tree.state.downcast_ref::<State>();
        if state.display.is_empty() {
            return;
        }
        // Draw the cached paragraph directly; `fill_text` would clone a String and
        // hash/look up the shared buffer cache on every frame.
        iced_text::Renderer::fill_paragraph(
            renderer,
            &state.paragraph,
            layout.bounds().position(),
            self.color,
            *viewport,
        );
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn char_width(text: &str) -> f32 {
        text.chars().count() as f32 * 10.0
    }

    #[test]
    fn truncate_keeps_text_that_fits() {
        assert_eq!(truncate_to_width("abc", 100.0, char_width), "abc");
    }

    #[test]
    fn truncate_adds_ellipsis_and_respects_max_width() {
        let result = truncate_to_width("abcdefghij", 55.0, char_width);
        assert_eq!(result, "abcd…");
        assert!(char_width(&result) <= 55.0);
    }

    #[test]
    fn truncate_handles_wide_cjk_and_trailing_spaces() {
        let result = truncate_to_width("整理本周读书笔记并归档", 65.0, char_width);
        assert_eq!(result, "整理本周读…");
        let spaced = truncate_to_width("hello world", 65.0, char_width);
        assert_eq!(spaced, "hello…");
    }

    #[test]
    fn single_line_collapses_line_breaks_and_tabs() {
        let flatten = |text: &'static str| single_line(Cow::Borrowed(text)).into_owned();
        assert_eq!(flatten("alpha\nbeta"), "alpha beta");
        assert_eq!(flatten("alpha\r\n\nbeta\tgamma"), "alpha beta gamma");
        assert_eq!(flatten("\n  alpha  \n"), "  alpha  ");
        assert_eq!(flatten("中文\n描述"), "中文 描述");
    }

    #[test]
    fn single_line_borrows_content_without_line_breaks() {
        let borrowed = single_line(Cow::Borrowed("plain title"));
        assert!(matches!(borrowed, Cow::Borrowed("plain title")));
    }

    #[test]
    fn truncate_returns_empty_when_even_ellipsis_does_not_fit() {
        assert_eq!(truncate_to_width("abc", 5.0, char_width), "");
        assert_eq!(truncate_to_width("abc", f32::INFINITY, char_width), "abc");
    }
}
