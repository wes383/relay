//! Anchored popup widget: attaches an overlay panel to its trigger widget.
//!
//! Used by Popover, DropdownMenu, Select, and date pickers. The popup is laid
//! out relative to the trigger's absolute bounds, clamped inside the viewport,
//! and drawn above a full-window click-capturing backdrop that emits `on_dismiss`.

use std::time::{Duration, Instant};

use iced::advanced::widget::{self, Widget};

use iced::advanced::{Clipboard, Layout, Shell, layout, mouse, overlay, renderer};

use iced::widget::opaque;

use iced::{Element, Event, Length, Rectangle, Renderer, Size, Theme, Vector};

use super::anchored_overlay::AnchoredOverlay;

use crate::logic::animation::{OVERLAY_CLOSE_DURATION, OVERLAY_DURATION, OVERLAY_SLIDE};

mod motion;

pub(in crate::ui::overlay::anchored) use self::motion::MotionState;

pub(in crate::ui::overlay::anchored) use self::motion::make_backdrop;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum AnchorAlign {
    Start,
    Center,
    End,
}

pub struct Anchored<'a, Message> {
    trigger: Element<'a, Message>,
    popup: Element<'a, Message>,
    open: bool,
    on_dismiss: Option<Message>,
    align: AnchorAlign,
    gap: f32,
    duration: Duration,
    close_duration: Duration,
    slide: f32,
}

impl<'a, Message: 'a> Anchored<'a, Message> {
    pub fn new(
        trigger: impl Into<Element<'a, Message>>,
        popup: impl Into<Element<'a, Message>>,
        open: bool,
        on_dismiss: Option<Message>,
    ) -> Self {
        Self {
            trigger: trigger.into(),
            popup: opaque(popup.into()),
            open,
            on_dismiss,
            align: AnchorAlign::Start,
            gap: 4.0,
            duration: OVERLAY_DURATION,
            close_duration: OVERLAY_CLOSE_DURATION,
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
        ]
    }

    fn diff(&self, tree: &mut widget::Tree) {
        tree.diff_children(&[self.trigger.as_widget(), self.popup.as_widget()]);
    }

    fn layout(
        &mut self,
        tree: &mut widget::Tree,
        renderer: &Renderer,
        limits: &layout::Limits,
    ) -> layout::Node {
        let trigger = self
            .trigger
            .as_widget_mut()
            .layout(&mut tree.children[0], renderer, limits);
        let state = tree.state.downcast_mut::<MotionState>();
        state.advance(
            self.open,
            self.duration,
            self.close_duration,
            Instant::now(),
        );
        trigger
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
        let progress = tree.state.downcast_ref::<MotionState>().value;
        let visible = self.open || progress > 0.0;
        let (trigger_tree, popup_trees) = tree.children.split_at_mut(1);
        let trigger_overlay = self.trigger.as_widget_mut().overlay(
            &mut trigger_tree[0],
            layout,
            renderer,
            viewport,
            translation,
        );
        let popup_overlay = match (visible, popup_trees.first_mut()) {
            (true, Some(popup_tree)) => {
                let backdrop = make_backdrop(self.on_dismiss.clone());
                let backdrop_tree = widget::Tree::new(&backdrop);
                let bounds = layout.bounds();
                let anchor = Rectangle {
                    x: bounds.x + translation.x,
                    y: bounds.y + translation.y,
                    width: bounds.width,
                    height: bounds.height,
                };
                Some(overlay::Element::new(Box::new(AnchoredOverlay {
                    popup: &mut self.popup,
                    popup_tree,
                    backdrop,
                    backdrop_tree,
                    anchor,
                    align: self.align,
                    gap: self.gap,
                    open: self.open,
                    progress,
                    slide: self.slide,
                    above: false,
                })))
            }
            _ => None,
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
