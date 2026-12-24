//! Draw-time translation wrapper for overlay enter/exit motion.
//!
//! Translating via the renderer transform (never scaling) keeps text and SVG
//! rasterization keys unchanged, so every frame reuses cached glyphs rather
//! than re-shaping and re-uploading them at a new font size.

use iced::advanced::widget::{self, Widget};
use iced::advanced::{Clipboard, Layout, Renderer as _, Shell, layout, mouse, overlay, renderer};
use iced::{Element, Event, Rectangle, Renderer, Size, Theme, Transformation, Vector};

/// Wraps a child element and applies a draw-time translation only.
///
/// Layout bounds stay at the final position so hit-testing remains stable for
/// the whole transition.
pub struct Motion<'a, Message> {
    content: Element<'a, Message>,
    translation: Vector,
    /// Fraction (0..1) of the remaining distance from the widget's final
    /// position to the bottom edge of the viewport. Used for toasts sliding up
    /// from the very bottom of the window.
    bottom_slide: f32,
}

impl<'a, Message: 'a> Motion<'a, Message> {
    pub fn new(content: impl Into<Element<'a, Message>>, translation: Vector) -> Self {
        Self {
            content: content.into(),
            translation,
            bottom_slide: 0.0,
        }
    }

    /// Slides the content up from the window's bottom edge by `remaining`
    /// (1.0 starts fully below the bottom edge, 0.0 is the final position).
    pub fn slide_from_bottom(content: impl Into<Element<'a, Message>>, remaining: f32) -> Self {
        Self {
            content: content.into(),
            translation: Vector::ZERO,
            bottom_slide: remaining.clamp(0.0, 1.0),
        }
    }
}

impl<Message> Widget<Message, Theme, Renderer> for Motion<'_, Message> {
    fn size(&self) -> Size<iced::Length> {
        self.content.as_widget().size()
    }

    fn size_hint(&self) -> Size<iced::Length> {
        self.content.as_widget().size_hint()
    }

    fn children(&self) -> Vec<widget::Tree> {
        vec![widget::Tree::new(&self.content)]
    }

    fn diff(&self, tree: &mut widget::Tree) {
        tree.diff_children(&[self.content.as_widget()]);
    }

    fn layout(
        &mut self,
        tree: &mut widget::Tree,
        renderer: &Renderer,
        limits: &layout::Limits,
    ) -> layout::Node {
        self.content
            .as_widget_mut()
            .layout(&mut tree.children[0], renderer, limits)
    }

    fn update(
        &mut self,
        tree: &mut widget::Tree,
        event: &Event,
        layout: Layout<'_>,
        cursor: mouse::Cursor,
        renderer: &Renderer,
        clipboard: &mut dyn Clipboard,
        shell: &mut Shell<'_, Message>,
        viewport: &Rectangle,
    ) {
        self.content.as_widget_mut().update(
            &mut tree.children[0],
            event,
            layout,
            cursor,
            renderer,
            clipboard,
            shell,
            viewport,
        );
    }

    fn mouse_interaction(
        &self,
        tree: &widget::Tree,
        layout: Layout<'_>,
        cursor: mouse::Cursor,
        viewport: &Rectangle,
        renderer: &Renderer,
    ) -> mouse::Interaction {
        self.content.as_widget().mouse_interaction(
            &tree.children[0],
            layout,
            cursor,
            viewport,
            renderer,
        )
    }

    fn operate(
        &mut self,
        tree: &mut widget::Tree,
        layout: Layout<'_>,
        renderer: &Renderer,
        operation: &mut dyn widget::Operation,
    ) {
        self.content
            .as_widget_mut()
            .operate(&mut tree.children[0], layout, renderer, operation);
    }

    fn draw(
        &self,
        tree: &widget::Tree,
        renderer: &mut Renderer,
        theme: &Theme,
        style: &renderer::Style,
        layout: Layout<'_>,
        cursor: mouse::Cursor,
        viewport: &Rectangle,
    ) {
        let mut translation = self.translation;
        if self.bottom_slide > 0.0 {
            let bounds = layout.bounds();
            let viewport_bottom = viewport.y + viewport.height;
            let distance = (viewport_bottom - bounds.y).max(0.0);
            translation.y += distance * self.bottom_slide;
        }
        let identity = translation.x.abs() < 1.0e-3 && translation.y.abs() < 1.0e-3;
        if identity {
            self.content.as_widget().draw(
                &tree.children[0],
                renderer,
                theme,
                style,
                layout,
                cursor,
                viewport,
            );
            return;
        }
        renderer.with_transformation(
            Transformation::translate(translation.x, translation.y),
            |renderer| {
                self.content.as_widget().draw(
                    &tree.children[0],
                    renderer,
                    theme,
                    style,
                    layout,
                    cursor,
                    viewport,
                );
            },
        );
    }

    fn overlay<'b>(
        &'b mut self,
        tree: &'b mut widget::Tree,
        layout: Layout<'b>,
        renderer: &Renderer,
        viewport: &Rectangle,
        translation: Vector,
    ) -> Option<overlay::Element<'b, Message, Theme, Renderer>> {
        self.content.as_widget_mut().overlay(
            &mut tree.children[0],
            layout,
            renderer,
            viewport,
            translation,
        )
    }
}

impl<'a, Message: 'a> From<Motion<'a, Message>> for Element<'a, Message> {
    fn from(motion: Motion<'a, Message>) -> Self {
        Element::new(motion)
    }
}
