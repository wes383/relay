//! Interactive row surface: hover/selected background plus drag-aware press forwarding.

use iced::advanced::widget::{self, Widget, tree};
use iced::advanced::{Clipboard, Layout, Renderer as _, Shell, layout, mouse, overlay, renderer};
use iced::{
    Background, Border, Color, Element, Event, Length, Point, Rectangle, Shadow, Size, Theme,
    Vector,
};

use crate::app::Message;
use crate::theme::Palette;

pub struct PressSurface<'a> {
    content: Element<'a, Message>,
    selected: bool,
    wide: bool,
    dragging: bool,
    focus_ring: bool,
    radius: f32,
    selected_background: Color,
    selected_hover_background: Option<Color>,
    hover_background: Color,
    content_text_color: Option<Color>,
    content_hover_text_color: Option<Color>,
    drag_cursor: mouse::Interaction,
    suppress_hover_while_dragging: bool,
    on_press: Box<dyn Fn(Point, Point, f32) -> Message + 'a>,
}

#[derive(Default)]
struct State {
    hovered: bool,
}

pub fn press_surface<'a>(
    content: impl Into<Element<'a, Message>>,
    selected: bool,
    wide: bool,
    palette: &Palette,
    dragging: bool,
    radius: f32,
    on_press: impl Fn(Point, Point, f32) -> Message + 'a,
) -> Element<'a, Message> {
    Element::new(PressSurface {
        content: content.into(),
        selected,
        wide,
        dragging,
        focus_ring: false,
        radius,
        selected_background: palette.ink.c150,
        selected_hover_background: Some(palette.ink.c200),
        hover_background: palette.canvas,
        content_text_color: None,
        content_hover_text_color: None,
        drag_cursor: mouse::Interaction::Pointer,
        suppress_hover_while_dragging: false,
        on_press: Box::new(on_press),
    })
}

pub fn sidebar_row_surface<'a>(
    content: impl Into<Element<'a, Message>>,
    active: bool,
    palette: &Palette,
    dragging: bool,
    focus_ring: bool,
    radius: f32,
    on_press: impl Fn(Point, Point, f32) -> Message + 'a,
) -> Element<'a, Message> {
    Element::new(PressSurface {
        content: content.into(),
        selected: active,
        wide: true,
        dragging,
        focus_ring,
        radius,
        selected_background: palette.ink.c250,
        selected_hover_background: None,
        hover_background: palette.ink.c200,
        content_text_color: Some(palette.ink.c700),
        content_hover_text_color: Some(palette.ink.c850),
        drag_cursor: mouse::Interaction::Grabbing,
        suppress_hover_while_dragging: true,
        on_press: Box::new(on_press),
    })
}

impl Widget<Message, Theme, iced::Renderer> for PressSurface<'_> {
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
        let hovered = cursor.is_over(layout.bounds());
        if state.hovered != hovered {
            state.hovered = hovered;
            shell.request_redraw();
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
        if shell.is_event_captured() {
            return;
        }
        if let Event::Mouse(mouse::Event::ButtonPressed(mouse::Button::Left)) = event
            && cursor.is_over(layout.bounds())
            && let Some(position) = cursor.position()
        {
            let bounds = layout.bounds();
            let local = Point::new(position.x - bounds.x, position.y - bounds.y);
            shell.publish((self.on_press)(position, local, bounds.width));
            shell.capture_event();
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
        if self.dragging {
            return self.drag_cursor;
        }
        let child = self.content.as_widget().mouse_interaction(
            &tree.children[0],
            layout,
            cursor,
            viewport,
            renderer,
        );
        if child != mouse::Interaction::None {
            return child;
        }
        if cursor.is_over(layout.bounds()) {
            mouse::Interaction::Pointer
        } else {
            mouse::Interaction::None
        }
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
        let hovered = cursor.is_over(layout.bounds())
            && !(self.suppress_hover_while_dragging && self.dragging);
        let background = if self.selected && self.wide {
            if hovered {
                self.selected_hover_background
                    .unwrap_or(self.selected_background)
            } else {
                self.selected_background
            }
        } else if hovered && !self.selected {
            self.hover_background
        } else {
            Color::TRANSPARENT
        };
        renderer_.fill_quad(
            renderer::Quad {
                bounds: layout.bounds(),
                border: Border::default()
                    .color(self.content_text_color.unwrap_or(self.selected_background))
                    .width(if self.focus_ring { 1.0 } else { 0.0 })
                    .rounded(self.radius),
                shadow: Shadow::default(),
                snap: true,
            },
            Background::Color(background),
        );
        let content_style = if hovered {
            self.content_hover_text_color.or(self.content_text_color)
        } else {
            self.content_text_color
        }
        .map_or(*style, |text_color| renderer::Style { text_color });
        self.content.as_widget().draw(
            &tree.children[0],
            renderer_,
            theme,
            &content_style,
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
