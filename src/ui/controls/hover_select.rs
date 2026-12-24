//! Wrapper that emits a message when the physical cursor moves onto its content.
//!
//! Unlike `mouse_area`, it ignores hover changes caused only by scrolling
//! content under a stationary cursor, so keyboard navigation is not overridden.

use iced::advanced::widget::{self, Widget, tree};
use iced::advanced::{Clipboard, Layout, Shell, layout, mouse, overlay};
use iced::{Element, Event, Length, Rectangle, Size, Theme, Vector};

pub struct HoverSelect<'a, Message> {
    content: Element<'a, Message>,
    on_enter: Message,
}

pub fn hover_select<'a, Message: Clone + 'a>(
    content: impl Into<Element<'a, Message>>,
    on_enter: Message,
) -> Element<'a, Message> {
    Element::new(HoverSelect {
        content: content.into(),
        on_enter,
    })
}

#[derive(Default)]
struct State {
    is_hovered: bool,
}

impl<Message: Clone> Widget<Message, Theme, iced::Renderer> for HoverSelect<'_, Message> {
    fn tag(&self) -> tree::Tag {
        tree::Tag::of::<State>()
    }

    fn state(&self) -> tree::State {
        tree::State::new(State::default())
    }

    fn children(&self) -> Vec<tree::Tree> {
        vec![tree::Tree::new(&self.content)]
    }

    fn diff(&self, tree: &mut tree::Tree) {
        tree.diff_children(std::slice::from_ref(&self.content));
    }

    fn size(&self) -> Size<Length> {
        self.content.as_widget().size()
    }

    fn layout(
        &mut self,
        tree: &mut tree::Tree,
        renderer: &iced::Renderer,
        limits: &layout::Limits,
    ) -> layout::Node {
        self.content
            .as_widget_mut()
            .layout(&mut tree.children[0], renderer, limits)
    }

    fn operate(
        &mut self,
        tree: &mut tree::Tree,
        layout: Layout<'_>,
        renderer: &iced::Renderer,
        operation: &mut dyn widget::Operation,
    ) {
        self.content
            .as_widget_mut()
            .operate(&mut tree.children[0], layout, renderer, operation);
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
        if shell.is_event_captured() {
            return;
        }
        if let Event::Mouse(mouse::Event::CursorMoved { .. }) = event {
            let state = tree.state.downcast_mut::<State>();
            let over = cursor.is_over(layout.bounds());
            if over && !state.is_hovered {
                state.is_hovered = true;
                shell.publish(self.on_enter.clone());
            } else if !over {
                state.is_hovered = false;
            }
        }
    }

    fn mouse_interaction(
        &self,
        tree: &tree::Tree,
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
        tree: &tree::Tree,
        renderer: &mut iced::Renderer,
        theme: &Theme,
        style: &iced::advanced::renderer::Style,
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

    fn overlay<'b>(
        &'b mut self,
        tree: &'b mut tree::Tree,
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

impl<'a, Message: Clone + 'a> From<HoverSelect<'a, Message>> for Element<'a, Message> {
    fn from(widget: HoverSelect<'a, Message>) -> Self {
        Element::new(widget)
    }
}
