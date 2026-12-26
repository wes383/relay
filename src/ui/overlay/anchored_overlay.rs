//! Overlay half of the [`super::anchored::Anchored`] widget: backdrop, placement, and event routing.

use iced::advanced::widget;

use iced::advanced::{Clipboard, Layout, Overlay, Renderer as _, Shell, layout, mouse, renderer};

use iced::{Element, Event, Point, Rectangle, Renderer, Size, Theme, Transformation, Vector};

use super::anchored::{AnchorAlign, MotionState, cursor_in_layout_space, shifted_rect_y};
use crate::logic::animation::overlay_slide_offset;

#[cfg(test)]
mod tests;

const VIEWPORT_MARGIN: f32 = 8.0;

pub(super) struct AnchoredOverlay<'a, 'b, Message> {
    pub(super) popup: &'b mut Element<'a, Message>,
    pub(super) popup_tree: &'b mut widget::Tree,
    pub(super) backdrop: &'b mut Element<'a, Message>,
    pub(super) backdrop_tree: &'b mut widget::Tree,
    pub(super) motion: &'b mut MotionState,
    pub(super) anchor: Rectangle,
    pub(super) align: AnchorAlign,
    pub(super) gap: f32,
    pub(super) open: bool,
    pub(super) slide: f32,
}

pub(super) fn popup_position(
    anchor: Rectangle,
    align: AnchorAlign,
    gap: f32,
    size: Size,
    bounds: Size,
) -> Point {
    let margin = VIEWPORT_MARGIN;
    let x = match align {
        AnchorAlign::Start => anchor.x,
        AnchorAlign::Center => anchor.x + (anchor.width - size.width) / 2.0,
        AnchorAlign::End => anchor.x + anchor.width - size.width,
    };
    let max_x = (bounds.width - size.width - margin).max(margin);
    let x = x.clamp(margin, max_x);

    let below = anchor.y + anchor.height + gap;
    let above = anchor.y - gap - size.height;
    let max_y = (bounds.height - size.height - margin).max(margin);
    let y = if below + size.height <= bounds.height - margin || above < margin {
        below
    } else {
        above
    };
    Point::new(x, y.clamp(margin, max_y))
}

impl<Message> AnchoredOverlay<'_, '_, Message> {
    fn slide_y(&self) -> f32 {
        overlay_slide_offset(self.motion.value(), self.motion.above, self.slide)
    }
}

impl<Message: Clone> Overlay<Message, Theme, Renderer> for AnchoredOverlay<'_, '_, Message> {
    fn layout(&mut self, renderer: &Renderer, bounds: Size) -> layout::Node {
        let limits = layout::Limits::new(Size::ZERO, bounds);
        let backdrop_node =
            self.backdrop
                .as_widget_mut()
                .layout(self.backdrop_tree, renderer, &limits);
        let popup_node = self
            .popup
            .as_widget_mut()
            .layout(self.popup_tree, renderer, &limits);
        let position = popup_position(
            self.anchor,
            self.align,
            self.gap,
            popup_node.bounds().size(),
            bounds,
        );
        self.motion.above = position.y < self.anchor.y;
        let popup_node = popup_node.translate(Vector::new(position.x, position.y));
        layout::Node::with_children(bounds, vec![backdrop_node, popup_node])
    }

    fn update(
        &mut self,
        event: &Event,
        layout: Layout<'_>,
        cursor: mouse::Cursor,
        renderer: &Renderer,
        clipboard: &mut dyn Clipboard,
        shell: &mut Shell<'_, Message>,
    ) {
        if !self.open {
            return;
        }
        let viewport = Rectangle::with_size(layout.bounds().size());
        let mut children = layout.children();
        let backdrop_layout = children.next().expect("backdrop layout");
        let popup_layout = children.next().expect("popup layout");
        let cursor_local = cursor_in_layout_space(cursor, self.slide_y());

        self.popup.as_widget_mut().update(
            self.popup_tree,
            event,
            popup_layout,
            cursor_local,
            renderer,
            clipboard,
            shell,
            &viewport,
        );
        if shell.is_event_captured() {
            return;
        }
        self.backdrop.as_widget_mut().update(
            self.backdrop_tree,
            event,
            backdrop_layout,
            cursor,
            renderer,
            clipboard,
            shell,
            &viewport,
        );
    }

    fn draw(
        &self,
        renderer: &mut Renderer,
        theme: &Theme,
        style: &renderer::Style,
        layout: Layout<'_>,
        cursor: mouse::Cursor,
    ) {
        let mut children = layout.children();
        let backdrop_layout = children.next().expect("backdrop layout");
        let popup_layout = children.next().expect("popup layout");
        let viewport = Rectangle::with_size(layout.bounds().size());
        let cursor_local = cursor_in_layout_space(cursor, self.slide_y());

        if self.open {
            self.backdrop.as_widget().draw(
                self.backdrop_tree,
                renderer,
                theme,
                style,
                backdrop_layout,
                cursor,
                &viewport,
            );
        }
        let slide_y = self.slide_y();
        if slide_y.abs() < 1.0e-3 {
            self.popup.as_widget().draw(
                self.popup_tree,
                renderer,
                theme,
                style,
                popup_layout,
                cursor_local,
                &viewport,
            );
            return;
        }
        let transform = Transformation::translate(0.0, slide_y);
        renderer.with_transformation(transform, |renderer| {
            self.popup.as_widget().draw(
                self.popup_tree,
                renderer,
                theme,
                style,
                popup_layout,
                cursor_local,
                &viewport,
            );
        });
    }

    fn mouse_interaction(
        &self,
        layout: Layout<'_>,
        cursor: mouse::Cursor,
        renderer: &Renderer,
    ) -> mouse::Interaction {
        if !self.open {
            return mouse::Interaction::None;
        }
        let slide_y = self.slide_y();
        if let Some(popup_layout) = layout.children().nth(1)
            && cursor
                .position_over(shifted_rect_y(popup_layout.bounds(), slide_y))
                .is_some()
        {
            let cursor_local = cursor_in_layout_space(cursor, slide_y);
            return self.popup.as_widget().mouse_interaction(
                self.popup_tree,
                popup_layout,
                cursor_local,
                &Rectangle::with_size(layout.bounds().size()),
                renderer,
            );
        }
        mouse::Interaction::None
    }

    fn operate(
        &mut self,
        layout: Layout<'_>,
        renderer: &Renderer,
        operation: &mut dyn widget::Operation,
    ) {
        if !self.open {
            return;
        }
        operation.container(None, layout.bounds());
        operation.traverse(&mut |operation| {
            let mut children = layout.children();
            let backdrop_layout = children.next().expect("backdrop layout");
            let popup_layout = children.next().expect("popup layout");
            self.popup
                .as_widget_mut()
                .operate(self.popup_tree, popup_layout, renderer, operation);
            self.backdrop.as_widget_mut().operate(
                self.backdrop_tree,
                backdrop_layout,
                renderer,
                operation,
            );
        });
    }

    fn overlay<'a>(
        &'a mut self,
        layout: Layout<'a>,
        renderer: &Renderer,
    ) -> Option<iced::advanced::overlay::Element<'a, Message, Theme, Renderer>> {
        if !self.open {
            return None;
        }
        let popup_layout = layout.children().nth(1)?;
        let viewport = Rectangle::with_size(layout.bounds().size());
        let slide_y = self.slide_y();
        self.popup.as_widget_mut().overlay(
            self.popup_tree,
            popup_layout,
            renderer,
            &viewport,
            Vector::new(0.0, slide_y),
        )
    }
}
