//! Hover probe that reports local cursor positions and exits without capturing events.

use iced::advanced::widget::{self, Widget, tree};
use iced::advanced::{Clipboard, Layout, Shell, layout, mouse, overlay};
use iced::{Element, Event, Length, Point, Rectangle, Size, Theme, Vector};

pub struct HoverArea<'a, Message> {
    content: Element<'a, Message>,
    on_hover: Box<dyn Fn(Point) -> Message + 'a>,
    on_exit: Message,
}

#[derive(Default)]
struct State {
    hovered: bool,
    cursor: Option<Point>,
    bounds: Option<Rectangle>,
}

pub fn hover_area<'a, Message: Clone + 'a>(
    content: impl Into<Element<'a, Message>>,
    on_hover: impl Fn(Point) -> Message + 'a,
    on_exit: Message,
) -> Element<'a, Message> {
    Element::new(HoverArea {
        content: content.into(),
        on_hover: Box::new(on_hover),
        on_exit,
    })
}

impl<Message: Clone> Widget<Message, Theme, iced::Renderer> for HoverArea<'_, Message> {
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
        let state = tree.state.downcast_mut::<State>();
        let cursor_position = cursor.position();
        let bounds = layout.bounds();
        if state.cursor != cursor_position || state.bounds != Some(bounds) {
            let was_hovered = state.hovered;
            state.hovered = cursor.is_over(bounds);
            state.cursor = cursor_position;
            state.bounds = Some(bounds);
            if state.hovered {
                if let Some(position) = cursor.position_in(bounds) {
                    shell.publish((self.on_hover)(position));
                }
            } else if was_hovered {
                shell.publish(self.on_exit.clone());
            }
        }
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

impl<'a, Message: Clone + 'a> From<HoverArea<'a, Message>> for Element<'a, Message> {
    fn from(area: HoverArea<'a, Message>) -> Self {
        Element::new(area)
    }
}
