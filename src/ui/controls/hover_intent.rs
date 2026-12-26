//! Hover-intent wrapper: publishes a message after the pointer stays inside
//! the child bounds for `delay`. Timers advance on `RedrawRequested` and keep
//! themselves alive with `shell.request_redraw()` without app-level messages.

use std::time::{Duration, Instant};

use iced::advanced::widget::{self, Widget};
use iced::advanced::{Clipboard, Layout, Shell, layout, mouse, overlay, renderer};
use iced::{Element, Event, Length, Rectangle, Size, Theme, Vector};

#[derive(Debug, Default)]
struct HoverIntentState {
    inside: bool,
    entered_at: Option<Instant>,
    fired: bool,
}

struct HoverIntent<'a, Message> {
    content: Element<'a, Message>,
    delay: Duration,
    message: Message,
}

pub(crate) fn hover_intent<'a, Message: Clone + 'a>(
    content: impl Into<Element<'a, Message>>,
    delay: Duration,
    message: Message,
) -> Element<'a, Message> {
    Element::new(HoverIntent {
        content: content.into(),
        delay,
        message,
    })
}

impl<Message: Clone> Widget<Message, Theme, iced::Renderer> for HoverIntent<'_, Message> {
    fn tag(&self) -> widget::tree::Tag {
        widget::tree::Tag::of::<HoverIntentState>()
    }

    fn state(&self) -> widget::tree::State {
        widget::tree::State::new(HoverIntentState::default())
    }

    fn size(&self) -> Size<Length> {
        self.content.as_widget().size()
    }

    fn size_hint(&self) -> Size<Length> {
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
        renderer: &iced::Renderer,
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
        renderer: &iced::Renderer,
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

        let state = tree.state.downcast_mut::<HoverIntentState>();
        if matches!(event, Event::Mouse(_) | Event::Touch(_) | Event::Window(_)) {
            let now_inside = cursor.is_over(layout.bounds());
            if now_inside && !state.inside {
                state.inside = true;
                let now = if let Event::Window(iced::window::Event::RedrawRequested(at)) = event {
                    *at
                } else {
                    Instant::now()
                };
                state.entered_at = Some(now);
                state.fired = false;
                shell.request_redraw();
            } else if !now_inside && state.inside {
                state.inside = false;
                state.entered_at = None;
                state.fired = false;
            }
        }
        if let Event::Window(iced::window::Event::RedrawRequested(now)) = event
            && state.inside
            && !state.fired
            && let Some(started) = state.entered_at
        {
            if now.saturating_duration_since(started) >= self.delay {
                state.fired = true;
                shell.publish(self.message.clone());
            } else {
                shell.request_redraw();
            }
        }
    }

    fn mouse_interaction(
        &self,
        tree: &widget::Tree,
        layout: Layout<'_>,
        cursor: mouse::Cursor,
        viewport: &Rectangle,
        renderer: &iced::Renderer,
    ) -> mouse::Interaction {
        self.content.as_widget().mouse_interaction(
            &tree.children[0],
            layout,
            cursor,
            viewport,
            renderer,
        )
    }

    fn draw(
        &self,
        tree: &widget::Tree,
        renderer: &mut iced::Renderer,
        theme: &Theme,
        style: &renderer::Style,
        layout: Layout<'_>,
        cursor: mouse::Cursor,
        viewport: &Rectangle,
    ) {
        self.content.as_widget().draw(
            &tree.children[0],
            renderer,
            theme,
            style,
            layout,
            cursor,
            viewport,
        );
    }

    fn operate(
        &mut self,
        tree: &mut widget::Tree,
        layout: Layout<'_>,
        renderer: &iced::Renderer,
        operation: &mut dyn widget::Operation,
    ) {
        self.content
            .as_widget_mut()
            .operate(&mut tree.children[0], layout, renderer, operation);
    }

    fn overlay<'b>(
        &'b mut self,
        tree: &'b mut widget::Tree,
        layout: Layout<'b>,
        renderer: &iced::Renderer,
        viewport: &Rectangle,
        translation: Vector,
    ) -> Option<overlay::Element<'b, Message, Theme, iced::Renderer>> {
        self.content.as_widget_mut().overlay(
            &mut tree.children[0],
            layout,
            renderer,
            viewport,
            translation,
        )
    }
}
