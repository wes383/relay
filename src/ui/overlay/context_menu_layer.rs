//! Full-window right-click menu layer: backdrop, cursor placement, and submenu motion.

use iced::advanced::widget;
use iced::advanced::widget::Widget;

use iced::advanced::{Clipboard, Layout, Renderer as _, Shell, layout, mouse, renderer};

use iced::widget::{container, mouse_area, space};

use iced::{Element, Event, Length, Point, Rectangle, Renderer, Size, Theme, Vector};

use super::{ContextSubmenuBuilder, OverlayContentBuilder};
use crate::logic::context_menu::{
    MenuPlacement, MenuPoint, context_menu_above_right, context_menu_position, submenu_position,
};
use crate::theme::Palette;

mod draw;
mod interaction;
mod motion;

use self::motion::ContextMenuMotion;

pub(crate) struct ContextMenuLayerProps<'a, Message> {
    pub build_menu: OverlayContentBuilder<'a, Message>,
    pub submenu_key: Option<u8>,
    pub build_submenu: ContextSubmenuBuilder<'a, Message>,
    pub submenu_offset: f32,
    pub palette: Palette,
    pub anchor: Point,
    pub placement: MenuPlacement,
    pub on_dismiss: Message,
    pub open: bool,
}

pub(crate) struct ContextMenuLayer<'a, Message> {
    backdrop: Element<'a, Message>,
    menu: Element<'a, Message>,
    submenu: Element<'a, Message>,
    build_menu: OverlayContentBuilder<'a, Message>,
    build_submenu: ContextSubmenuBuilder<'a, Message>,
    base_palette: Palette,
    anchor: Point,
    placement: MenuPlacement,
    submenu_key: Option<u8>,
    submenu_offset: f32,
    built_menu_value: f32,
    built_submenu_value: f32,
    built_submenu_key: Option<u8>,
    open: bool,
}

pub(crate) fn context_menu_layer<'a, Message: Clone + 'a>(
    props: ContextMenuLayerProps<'a, Message>,
) -> Element<'a, Message> {
    let surface = container(space()).width(Length::Fill).height(Length::Fill);
    let backdrop = mouse_area(surface).on_press(props.on_dismiss).into();
    let initial_palette = crate::theme::faded(&props.palette, 0.0);
    let menu = (props.build_menu)(&initial_palette);
    let submenu = match props.submenu_key {
        Some(key) => (props.build_submenu)(key, &initial_palette),
        None => space().into(),
    };
    Element::new(ContextMenuLayer {
        backdrop,
        menu,
        submenu,
        build_menu: props.build_menu,
        build_submenu: props.build_submenu,
        base_palette: props.palette,
        anchor: props.anchor,
        placement: props.placement,
        submenu_key: props.submenu_key,
        submenu_offset: props.submenu_offset,
        built_menu_value: 0.0,
        built_submenu_value: 0.0,
        built_submenu_key: props.submenu_key,
        open: props.open,
    })
}

impl<'a, Message: Clone + 'a> Widget<Message, Theme, Renderer> for ContextMenuLayer<'a, Message> {
    fn tag(&self) -> widget::tree::Tag {
        widget::tree::Tag::of::<ContextMenuMotion>()
    }

    fn state(&self) -> widget::tree::State {
        widget::tree::State::new(ContextMenuMotion::new(
            self.submenu_key,
            self.submenu_offset,
        ))
    }

    fn children(&self) -> Vec<widget::Tree> {
        vec![
            widget::Tree::new(&self.backdrop),
            widget::Tree::new(&self.menu),
            widget::Tree::new(&self.submenu),
        ]
    }

    fn diff(&self, tree: &mut widget::Tree) {
        tree.diff_children(&[
            self.backdrop.as_widget(),
            self.menu.as_widget(),
            self.submenu.as_widget(),
        ]);
    }

    fn size(&self) -> Size<Length> {
        Size::new(Length::Fill, Length::Fill)
    }

    fn layout(
        &mut self,
        tree: &mut widget::Tree,
        renderer: &Renderer,
        limits: &layout::Limits,
    ) -> layout::Node {
        let (active_submenu, active_offset) = self.prepare_layout(tree);
        let bounds = limits.max();
        let child_limits = layout::Limits::new(Size::ZERO, bounds);
        let backdrop_node =
            self.backdrop
                .as_widget_mut()
                .layout(&mut tree.children[0], renderer, &child_limits);
        let menu_node =
            self.menu
                .as_widget_mut()
                .layout(&mut tree.children[1], renderer, &child_limits);
        let menu_size = menu_node.bounds().size();
        let viewport = (bounds.width, bounds.height);
        let position = match self.placement {
            MenuPlacement::Pointer => context_menu_position(
                (self.anchor.x, self.anchor.y),
                (menu_size.width, menu_size.height),
                viewport,
            ),
            MenuPlacement::AboveRight => context_menu_above_right(
                (self.anchor.x, self.anchor.y),
                (menu_size.width, menu_size.height),
                viewport,
            ),
        };
        let menu_node = menu_node.translate(Vector::new(position.x, position.y));
        let mut nodes = vec![backdrop_node, menu_node];

        let submenu_node =
            self.submenu
                .as_widget_mut()
                .layout(&mut tree.children[2], renderer, &child_limits);
        if active_submenu.is_some() {
            let submenu_size = submenu_node.bounds().size();
            let submenu_position = submenu_position(
                MenuPoint {
                    x: position.x,
                    y: position.y,
                },
                menu_size.width,
                active_offset,
                (submenu_size.width, submenu_size.height),
                (bounds.width, bounds.height),
            );
            nodes.push(submenu_node.translate(Vector::new(submenu_position.x, submenu_position.y)));
        } else {
            nodes.push(submenu_node);
        }
        layout::Node::with_children(bounds, nodes)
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
        _viewport: &Rectangle,
    ) {
        self.update_layer(
            tree, event, layout, cursor, renderer, clipboard, shell, _viewport,
        )
    }

    fn mouse_interaction(
        &self,
        tree: &widget::Tree,
        layout: Layout<'_>,
        cursor: mouse::Cursor,
        viewport: &Rectangle,
        renderer: &Renderer,
    ) -> mouse::Interaction {
        self.mouse_interaction_layer(tree, layout, cursor, viewport, renderer)
    }

    fn operate(
        &mut self,
        tree: &mut widget::Tree,
        layout: Layout<'_>,
        renderer: &Renderer,
        operation: &mut dyn widget::Operation,
    ) {
        if !self.open {
            return;
        }
        let submenu_active = self.built_submenu_key.is_some() && Self::submenu_layout_active(tree);
        operation.container(None, layout.bounds());
        operation.traverse(&mut |op| {
            let mut layouts = layout.children();
            if let Some(backdrop_layout) = layouts.next() {
                self.backdrop.as_widget_mut().operate(
                    &mut tree.children[0],
                    backdrop_layout,
                    renderer,
                    op,
                );
            }
            if let Some(menu_layout) = layouts.next() {
                self.menu
                    .as_widget_mut()
                    .operate(&mut tree.children[1], menu_layout, renderer, op);
            }
            if submenu_active && let Some(submenu_layout) = layouts.next() {
                self.submenu.as_widget_mut().operate(
                    &mut tree.children[2],
                    submenu_layout,
                    renderer,
                    op,
                );
            }
        });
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
        self.draw_layer(tree, renderer, theme, style, layout, cursor, viewport)
    }
}
