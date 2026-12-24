//! Draggable vertical resize handle with hover/drag indicator line.

use iced::advanced::widget::{self, Widget, tree};
use iced::advanced::{Clipboard, Layout, Renderer as _, Shell, layout, mouse, renderer};
use iced::border;
use iced::gradient::{ColorStop, Linear};
use iced::{Background, Element, Event, Gradient, Length, Point, Radians, Rectangle, Size, Theme};

use crate::theme::Palette;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ResizeEdge {
    Left,
    Center,
}

#[derive(Debug, Default)]
struct State {
    hovered: bool,
}

pub struct ResizeHandle<'a, Message> {
    edge: ResizeEdge,
    width: f32,
    dragging: bool,
    line_inset: f32,
    line_fade: f32,
    palette: Palette,
    on_press: Box<dyn Fn(Point) -> Message + 'a>,
}

pub fn resize_handle<'a, Message: 'a>(
    edge: ResizeEdge,
    width: f32,
    dragging: bool,
    line_inset: f32,
    line_fade: f32,
    on_press: impl Fn(Point) -> Message + 'a,
    p: &Palette,
) -> Element<'a, Message> {
    Element::new(ResizeHandle {
        edge,
        width,
        dragging,
        line_inset,
        line_fade,
        palette: *p,
        on_press: Box::new(on_press),
    })
}

impl<Message> Widget<Message, Theme, iced::Renderer> for ResizeHandle<'_, Message> {
    fn tag(&self) -> tree::Tag {
        tree::Tag::of::<State>()
    }

    fn state(&self) -> tree::State {
        tree::State::new(State::default())
    }

    fn size(&self) -> Size<Length> {
        Size {
            width: Length::Fixed(self.width),
            height: Length::Fill,
        }
    }

    fn layout(
        &mut self,
        _tree: &mut widget::Tree,
        _renderer: &iced::Renderer,
        limits: &layout::Limits,
    ) -> layout::Node {
        layout::atomic(limits, Length::Fixed(self.width), Length::Fill)
    }

    fn update(
        &mut self,
        tree: &mut widget::Tree,
        event: &Event,
        layout: Layout<'_>,
        cursor: mouse::Cursor,
        _renderer: &iced::Renderer,
        _clipboard: &mut dyn Clipboard,
        shell: &mut Shell<'_, Message>,
        _viewport: &Rectangle,
    ) {
        let hovered = cursor.is_over(layout.bounds());
        let state = tree.state.downcast_mut::<State>();
        if state.hovered != hovered {
            state.hovered = hovered;
            shell.request_redraw();
        }

        if let Event::Mouse(mouse::Event::ButtonPressed(mouse::Button::Left)) = event
            && hovered
            && let Some(point) = cursor.position()
        {
            shell.publish((self.on_press)(point));
            shell.capture_event();
        }
    }

    fn mouse_interaction(
        &self,
        _tree: &widget::Tree,
        layout: Layout<'_>,
        cursor: mouse::Cursor,
        _viewport: &Rectangle,
        _renderer: &iced::Renderer,
    ) -> mouse::Interaction {
        if self.dragging || cursor.is_over(layout.bounds()) {
            mouse::Interaction::ResizingHorizontally
        } else {
            mouse::Interaction::None
        }
    }

    fn draw(
        &self,
        _tree: &widget::Tree,
        renderer: &mut iced::Renderer,
        _theme: &Theme,
        _style: &renderer::Style,
        layout: Layout<'_>,
        cursor: mouse::Cursor,
        _viewport: &Rectangle,
    ) {
        let bounds = layout.bounds();
        let hovered = cursor.is_over(bounds);
        if !self.dragging && !hovered {
            return;
        }

        let color = if self.dragging {
            self.palette.ink.c500
        } else {
            self.palette.ink.c300
        };
        let inset = self.line_inset.min(bounds.height / 2.0);
        let line_height = bounds.height - inset * 2.0;
        if line_height <= 0.0 {
            return;
        }
        let line_x = match self.edge {
            ResizeEdge::Left => bounds.x,
            ResizeEdge::Center => bounds.x + bounds.width / 2.0,
        };
        let background = if self.line_fade > 0.0 && line_height > self.line_fade * 2.0 {
            let fade = self.line_fade / line_height;
            let mut transparent = color;
            transparent.a = 0.0;
            let gradient = Linear::new(Radians::PI).add_stops([
                ColorStop {
                    offset: 0.0,
                    color: transparent,
                },
                ColorStop {
                    offset: fade,
                    color,
                },
                ColorStop {
                    offset: 1.0 - fade,
                    color,
                },
                ColorStop {
                    offset: 1.0,
                    color: transparent,
                },
            ]);
            Background::Gradient(Gradient::Linear(gradient))
        } else {
            Background::Color(color)
        };
        renderer.fill_quad(
            renderer::Quad {
                bounds: Rectangle {
                    x: line_x,
                    y: bounds.y + inset,
                    width: 1.0,
                    height: line_height,
                },
                border: border::rounded(0.5),
                ..renderer::Quad::default()
            },
            background,
        );
    }
}

impl<'a, Message: 'a> From<ResizeHandle<'a, Message>> for Element<'a, Message> {
    fn from(handle: ResizeHandle<'a, Message>) -> Self {
        Element::new(handle)
    }
}
