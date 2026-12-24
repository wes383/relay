//! Full-window right-click menu layer: backdrop, cursor placement, and submenu flip.

use iced::advanced::widget;

use iced::advanced::widget::Widget;

use iced::advanced::{Clipboard, Layout, Renderer as _, Shell, layout, mouse, renderer};

use iced::widget::{container, mouse_area, space};

use iced::{
    Element, Event, Length, Point, Rectangle, Renderer, Size, Theme, Transformation, Vector,
};

use crate::logic::animation::{OVERLAY_SLIDE, overlay_slide_offset};

use crate::logic::context_menu::{MenuPoint, context_menu_position, submenu_position};

mod draw;

mod interaction;

pub(crate) struct ContextMenuLayer<'a, Message> {
    backdrop: Element<'a, Message>,
    menu: Element<'a, Message>,
    submenu: Option<Element<'a, Message>>,
    anchor: Point,
    submenu_offset: f32,
    progress: f32,
    closing: bool,
}

pub(crate) fn context_menu_layer<'a, Message: Clone + 'a>(
    menu: Element<'a, Message>,
    submenu: Option<Element<'a, Message>>,
    anchor: Point,
    submenu_offset: f32,
    on_dismiss: Message,
    progress: f32,
    closing: bool,
) -> Element<'a, Message> {
    let surface = container(space()).width(Length::Fill).height(Length::Fill);
    let backdrop = mouse_area(surface).on_press(on_dismiss).into();
    Element::new(ContextMenuLayer {
        backdrop,
        menu,
        submenu,
        anchor,
        submenu_offset,
        progress,
        closing,
    })
}

fn overlay_transform(progress: f32) -> Transformation {
    let slide = overlay_slide_offset(progress, false, OVERLAY_SLIDE);
    Transformation::translate(0.0, slide)
}

impl<Message: Clone> Widget<Message, Theme, Renderer> for ContextMenuLayer<'_, Message> {
    fn children(&self) -> Vec<widget::Tree> {
        let mut trees = vec![
            widget::Tree::new(&self.backdrop),
            widget::Tree::new(&self.menu),
        ];
        if let Some(submenu) = &self.submenu {
            trees.push(widget::Tree::new(submenu));
        }
        trees
    }

    fn diff(&self, tree: &mut widget::Tree) {
        if let Some(submenu) = &self.submenu {
            tree.diff_children(&[
                self.backdrop.as_widget(),
                self.menu.as_widget(),
                submenu.as_widget(),
            ]);
        } else {
            tree.diff_children(&[self.backdrop.as_widget(), self.menu.as_widget()]);
        }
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
        let position = context_menu_position(
            (self.anchor.x, self.anchor.y),
            (menu_size.width, menu_size.height),
            (bounds.width, bounds.height),
        );
        let menu_node = menu_node.translate(Vector::new(position.x, position.y));
        let mut nodes = vec![backdrop_node, menu_node];

        if let (Some(submenu), Some(submenu_tree)) =
            (self.submenu.as_mut(), tree.children.get_mut(2))
        {
            let submenu_node =
                submenu
                    .as_widget_mut()
                    .layout(submenu_tree, renderer, &child_limits);
            let submenu_size = submenu_node.bounds().size();
            let submenu_position = submenu_position(
                MenuPoint {
                    x: position.x,
                    y: position.y,
                },
                menu_size.width,
                self.submenu_offset,
                (submenu_size.width, submenu_size.height),
                (bounds.width, bounds.height),
            );
            nodes.push(submenu_node.translate(Vector::new(submenu_position.x, submenu_position.y)));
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
        if self.closing {
            return;
        }
        operation.container(None, layout.bounds());
        operation.traverse(&mut |op| {
            let mut layouts = layout.children();
            let Some(backdrop_layout) = layouts.next() else {
                return;
            };
            let Some(menu_layout) = layouts.next() else {
                return;
            };
            self.menu
                .as_widget_mut()
                .operate(&mut tree.children[1], menu_layout, renderer, op);
            self.backdrop.as_widget_mut().operate(
                &mut tree.children[0],
                backdrop_layout,
                renderer,
                op,
            );
            if let (Some(submenu), Some(submenu_tree), Some(submenu_layout)) = (
                self.submenu.as_mut(),
                tree.children.get_mut(2),
                layouts.next(),
            ) {
                submenu
                    .as_widget_mut()
                    .operate(submenu_tree, submenu_layout, renderer, op);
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
