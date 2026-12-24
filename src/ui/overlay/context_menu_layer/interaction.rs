use super::*;
use iced::advanced::widget;
use iced::advanced::{Clipboard, Layout, Shell, mouse};
use iced::{Event, Rectangle, Renderer};

impl<Message: Clone> ContextMenuLayer<'_, Message> {
    // Mirrors the Widget trait method signature, delegated from the trait impl.
    #[allow(clippy::too_many_arguments)]
    pub(super) fn update_layer(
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
        if self.closing {
            return;
        }
        let viewport = Rectangle::with_size(layout.bounds().size());
        let mut layouts = layout.children();
        let Some(backdrop_layout) = layouts.next() else {
            return;
        };
        let Some(menu_layout) = layouts.next() else {
            return;
        };
        let submenu_layout = layouts.next();

        if let (Some(submenu), Some(submenu_tree), Some(submenu_layout)) = (
            self.submenu.as_mut(),
            tree.children.get_mut(2),
            submenu_layout,
        ) {
            submenu.as_widget_mut().update(
                submenu_tree,
                event,
                submenu_layout,
                cursor,
                renderer,
                clipboard,
                shell,
                &viewport,
            );
            if shell.is_event_captured() {
                return;
            }
        }
        self.menu.as_widget_mut().update(
            &mut tree.children[1],
            event,
            menu_layout,
            cursor,
            renderer,
            clipboard,
            shell,
            &viewport,
        );
        if shell.is_event_captured() {
            return;
        }

        let cursor_position = cursor.position();
        let over_popup = cursor_position.is_some_and(|position| {
            menu_layout.bounds().contains(position)
                || submenu_layout.is_some_and(|layout| layout.bounds().contains(position))
        });
        if over_popup {
            if matches!(
                event,
                Event::Mouse(mouse::Event::ButtonPressed(
                    mouse::Button::Left | mouse::Button::Right
                ))
            ) {
                shell.capture_event();
            }
            return;
        }
        if matches!(event, Event::Mouse(mouse::Event::WheelScrolled { .. })) {
            shell.capture_event();
            return;
        }
        self.backdrop.as_widget_mut().update(
            &mut tree.children[0],
            event,
            backdrop_layout,
            cursor,
            renderer,
            clipboard,
            shell,
            &viewport,
        );
    }
}

impl<Message: Clone> ContextMenuLayer<'_, Message> {
    pub(super) fn mouse_interaction_layer(
        &self,
        tree: &widget::Tree,
        layout: Layout<'_>,
        cursor: mouse::Cursor,
        viewport: &Rectangle,
        renderer: &Renderer,
    ) -> mouse::Interaction {
        if self.closing {
            return mouse::Interaction::None;
        }
        let mut layouts = layout.children();
        let _backdrop = layouts.next();
        let Some(menu_layout) = layouts.next() else {
            return mouse::Interaction::None;
        };
        if let (Some(submenu), Some(submenu_tree), Some(submenu_layout)) =
            (self.submenu.as_ref(), tree.children.get(2), layouts.next())
            && cursor.is_over(submenu_layout.bounds())
        {
            return submenu.as_widget().mouse_interaction(
                submenu_tree,
                submenu_layout,
                cursor,
                viewport,
                renderer,
            );
        }
        if cursor.is_over(menu_layout.bounds()) {
            return self.menu.as_widget().mouse_interaction(
                &tree.children[1],
                menu_layout,
                cursor,
                viewport,
                renderer,
            );
        }
        mouse::Interaction::None
    }
}
