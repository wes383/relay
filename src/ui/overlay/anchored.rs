//! Anchored popup widget: attaches an overlay panel to its trigger widget.
//!
//! Owns a single widget-local motion progress advanced on `RedrawRequested`
//! using the frame timestamp and continued via `shell.request_redraw()`. The
//! same progress drives both slide and palette fade inside the popup builder,
//! so each menu instance animates independently without app-level frame ticks.

use std::time::Duration;

use iced::advanced::widget::{self, Widget};

use iced::advanced::{Clipboard, Layout, Shell, layout, mouse, overlay, renderer};

use iced::{Element, Event, Length, Rectangle, Renderer, Size, Theme, Vector};

use super::OverlayContentBuilder;
use super::anchored_overlay::AnchoredOverlay;

use crate::logic::animation::{MENU_CLOSE_DURATION, MENU_DURATION, OVERLAY_SLIDE};
use crate::theme::{self, Palette};

mod motion;
mod sync;

pub(in crate::ui::overlay) use self::motion::MotionState;
use self::motion::make_backdrop;
pub(crate) use self::motion::{cursor_in_layout_space, shifted_rect_y};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum AnchorAlign {
    Start,
    Center,
    End,
}

pub struct Anchored<'a, Message> {
    trigger: Element<'a, Message>,
    popup: Element<'a, Message>,
    popup_builder: OverlayContentBuilder<'a, Message>,
    base_palette: Palette,
    built_value: f32,
    backdrop: Element<'a, Message>,
    open: bool,
    align: AnchorAlign,
    gap: f32,
    duration: Duration,
    close_duration: Duration,
    slide: f32,
}

impl<'a, Message: Clone + 'a> Anchored<'a, Message> {
    pub fn new<F>(
        trigger: impl Into<Element<'a, Message>>,
        base_palette: Palette,
        popup_builder: F,
        open: bool,
        on_dismiss: Option<Message>,
    ) -> Self
    where
        F: Fn(&Palette) -> Element<'a, Message> + 'a,
    {
        let popup_builder = Box::new(popup_builder);
        let popup = popup_builder(&theme::faded(&base_palette, 0.0));
        Self {
            trigger: trigger.into(),
            popup,
            popup_builder,
            base_palette,
            built_value: 0.0,
            backdrop: make_backdrop(on_dismiss),
            open,
            align: AnchorAlign::Start,
            gap: 4.0,
            duration: MENU_DURATION,
            close_duration: MENU_CLOSE_DURATION,
            slide: OVERLAY_SLIDE,
        }
    }

    pub fn align(mut self, align: AnchorAlign) -> Self {
        self.align = align;
        self
    }

    pub fn gap(mut self, gap: f32) -> Self {
        self.gap = gap;
        self
    }

    pub fn duration(mut self, duration: Duration) -> Self {
        self.duration = duration;
        self
    }

    pub fn close_duration(mut self, duration: Duration) -> Self {
        self.close_duration = duration;
        self
    }

    pub fn slide(mut self, slide: f32) -> Self {
        self.slide = slide;
        self
    }
}

impl<'a, Message: Clone + 'a> Widget<Message, Theme, Renderer> for Anchored<'a, Message> {
    fn tag(&self) -> widget::tree::Tag {
        widget::tree::Tag::of::<MotionState>()
    }

    fn state(&self) -> widget::tree::State {
        widget::tree::State::new(MotionState::default())
    }

    fn size(&self) -> Size<Length> {
        self.trigger.as_widget().size()
    }

    fn size_hint(&self) -> Size<Length> {
        self.trigger.as_widget().size_hint()
    }

    fn children(&self) -> Vec<widget::Tree> {
        vec![
            widget::Tree::new(&self.trigger),
            widget::Tree::new(&self.popup),
            widget::Tree::new(&self.backdrop),
        ]
    }

    fn diff(&self, tree: &mut widget::Tree) {
        tree.diff_children(&[
            self.trigger.as_widget(),
            self.popup.as_widget(),
            self.backdrop.as_widget(),
        ]);
    }

    fn layout(
        &mut self,
        tree: &mut widget::Tree,
        renderer: &Renderer,
        limits: &layout::Limits,
    ) -> layout::Node {
        self.sync_popup_from_state(tree);
        self.trigger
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
        self.trigger.as_widget_mut().update(
            &mut tree.children[0],
            event,
            layout,
            cursor,
            renderer,
            clipboard,
            shell,
            viewport,
        );
        if let Event::Window(iced::window::Event::RedrawRequested(now)) = event {
            let animating = self.advance_motion(tree, *now);
            if animating {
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
        renderer: &Renderer,
    ) -> mouse::Interaction {
        self.trigger.as_widget().mouse_interaction(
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
        renderer: &mut Renderer,
        theme: &Theme,
        style: &renderer::Style,
        layout: Layout<'_>,
        cursor: mouse::Cursor,
        viewport: &Rectangle,
    ) {
        self.trigger.as_widget().draw(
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
        renderer: &Renderer,
        operation: &mut dyn widget::Operation,
    ) {
        self.trigger
            .as_widget_mut()
            .operate(&mut tree.children[0], layout, renderer, operation);
    }

    fn overlay<'b>(
        &'b mut self,
        tree: &'b mut widget::Tree,
        layout: Layout<'b>,
        renderer: &Renderer,
        viewport: &Rectangle,
        translation: Vector,
    ) -> Option<overlay::Element<'b, Message, Theme, Renderer>> {
        let progress = tree.state.downcast_ref::<MotionState>().value();
        // Self-heal popup content if an enclosing popup rebuilt this `Element`
        // after our `update` ran on the same frame.
        self.sync_popup(tree, progress);
        let visible = self.open || progress > 0.0;
        let bounds = layout.bounds();
        let anchor = Rectangle {
            x: bounds.x + translation.x,
            y: bounds.y + translation.y,
            width: bounds.width,
            height: bounds.height,
        };
        let motion = tree.state.downcast_mut::<MotionState>();
        let (first, rest) = tree.children.split_at_mut(1);
        let (popup_trees, backdrop_trees) = rest.split_at_mut(1);
        let trigger_overlay = self.trigger.as_widget_mut().overlay(
            &mut first[0],
            layout,
            renderer,
            viewport,
            translation,
        );
        let popup_overlay = if visible {
            Some(overlay::Element::new(Box::new(AnchoredOverlay {
                popup: &mut self.popup,
                popup_tree: &mut popup_trees[0],
                backdrop: &mut self.backdrop,
                backdrop_tree: &mut backdrop_trees[0],
                motion,
                anchor,
                align: self.align,
                gap: self.gap,
                open: self.open,
                slide: self.slide,
            })))
        } else {
            None
        };
        if trigger_overlay.is_some() || popup_overlay.is_some() {
            Some(
                overlay::Group::with_children(
                    trigger_overlay.into_iter().chain(popup_overlay).collect(),
                )
                .overlay(),
            )
        } else {
            None
        }
    }
}

impl<'a, Message: Clone + 'a> From<Anchored<'a, Message>> for Element<'a, Message> {
    fn from(anchored: Anchored<'a, Message>) -> Self {
        Element::new(anchored)
    }
}
