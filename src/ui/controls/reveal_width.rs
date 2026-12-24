//! Horizontally clipped width reveal for the collapsible side panels.
//!
//! The child keeps its full width layout while the visible node width follows
//! `progress`; the child is shifted inside that clip according to `anchor`.
//! Only translation/clipping is involved (no draw-time scaling), so text and
//! icon caches stay warm throughout the transition.

use iced::advanced::widget::{self, Widget, tree};
use iced::advanced::{Clipboard, Layout, Renderer as _, Shell, layout, mouse, overlay, renderer};
use iced::{Element, Event, Length, Point, Rectangle, Size, Theme, Vector};

use crate::app::Message;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum RevealAnchor {
    Left,
    Right,
    Center,
}

pub struct RevealWidth<'a> {
    content: Element<'a, Message>,
    min_width: f32,
    max_width: f32,
    progress: f32,
    anchor: RevealAnchor,
}

#[derive(Default)]
struct State;

pub fn reveal_width<'a>(
    content: impl Into<Element<'a, Message>>,
    min_width: f32,
    max_width: f32,
    progress: f32,
    anchor: RevealAnchor,
) -> Element<'a, Message> {
    Element::new(RevealWidth {
        content: content.into(),
        min_width: min_width.min(max_width).max(0.0),
        max_width: max_width.max(0.0),
        progress: progress.clamp(0.0, 1.0),
        anchor,
    })
}

impl Widget<Message, Theme, iced::Renderer> for RevealWidth<'_> {
    fn tag(&self) -> tree::Tag {
        tree::Tag::of::<State>()
    }

    fn state(&self) -> tree::State {
        tree::State::new(State)
    }

    fn children(&self) -> Vec<tree::Tree> {
        vec![tree::Tree::new(&self.content)]
    }

    fn diff(&self, tree: &mut tree::Tree) {
        tree.diff_children(std::slice::from_ref(&self.content));
    }

    fn size(&self) -> Size<Length> {
        Size::new(
            Length::Fixed(self.max_width),
            self.content.as_widget().size().height,
        )
    }

    fn layout(
        &mut self,
        tree: &mut tree::Tree,
        renderer: &iced::Renderer,
        limits: &layout::Limits,
    ) -> layout::Node {
        let child_limits = layout::Limits::new(
            Size::new(self.max_width, limits.min().height),
            Size::new(self.max_width, limits.max().height),
        );
        let child =
            self.content
                .as_widget_mut()
                .layout(&mut tree.children[0], renderer, &child_limits);
        let full = child.size();
        let visible_width = self.min_width + (self.max_width - self.min_width) * self.progress;
        let offset_x = match self.anchor {
            RevealAnchor::Left => 0.0,
            RevealAnchor::Right => visible_width - full.width,
            RevealAnchor::Center => (visible_width - full.width) / 2.0,
        };
        let child = child.move_to(Point::new(offset_x, 0.0));
        layout::Node::with_children(Size::new(visible_width, full.height), vec![child])
    }

    fn operate(
        &mut self,
        tree: &mut tree::Tree,
        layout: Layout<'_>,
        renderer: &iced::Renderer,
        operation: &mut dyn widget::Operation,
    ) {
        if layout.bounds().width <= 0.0 {
            return;
        }
        self.content.as_widget_mut().operate(
            &mut tree.children[0],
            layout.child(0),
            renderer,
            operation,
        );
    }

    fn update(
        &mut self,
        tree: &mut tree::Tree,
        event: &Event,
        layout: Layout<'_>,
        cursor: mouse::Cursor,
        renderer: &iced::Renderer,
        clipboard: &mut dyn Clipboard,
        shell: &mut Shell<'_, Message>,
        viewport: &Rectangle,
    ) {
        if layout.bounds().width <= 0.0 {
            return;
        }
        if let Event::Mouse(_) = event
            && let Some(position) = cursor.position()
            && !layout.bounds().contains(position)
        {
            return;
        }
        self.content.as_widget_mut().update(
            &mut tree.children[0],
            event,
            layout.child(0),
            cursor,
            renderer,
            clipboard,
            shell,
            viewport,
        );
    }

    fn mouse_interaction(
        &self,
        tree: &tree::Tree,
        layout: Layout<'_>,
        cursor: mouse::Cursor,
        viewport: &Rectangle,
        renderer: &iced::Renderer,
    ) -> mouse::Interaction {
        if layout.bounds().width <= 0.0 || !cursor.is_over(layout.bounds()) {
            return mouse::Interaction::None;
        }
        self.content.as_widget().mouse_interaction(
            &tree.children[0],
            layout.child(0),
            cursor,
            viewport,
            renderer,
        )
    }

    fn draw(
        &self,
        tree: &tree::Tree,
        renderer_: &mut iced::Renderer,
        theme: &Theme,
        style: &renderer::Style,
        layout: Layout<'_>,
        cursor: mouse::Cursor,
        viewport: &Rectangle,
    ) {
        let Some(visible) = layout.bounds().intersection(viewport) else {
            return;
        };
        if visible.width <= 0.0 {
            return;
        }
        renderer_.with_layer(visible, |renderer| {
            self.content.as_widget().draw(
                &tree.children[0],
                renderer,
                theme,
                style,
                layout.child(0),
                cursor,
                &visible,
            );
        });
    }

    fn overlay<'b>(
        &'b mut self,
        tree: &'b mut tree::Tree,
        layout: Layout<'b>,
        renderer: &iced::Renderer,
        viewport: &Rectangle,
        translation: Vector,
    ) -> Option<overlay::Element<'b, Message, Theme, iced::Renderer>> {
        let visible = layout.bounds().intersection(viewport)?;
        if visible.width <= 0.0 {
            return None;
        }
        self.content.as_widget_mut().overlay(
            &mut tree.children[0],
            layout.child(0),
            renderer,
            &visible,
            translation,
        )
    }
}
