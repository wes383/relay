use super::*;
use crate::ui::overlay::anchored::{cursor_in_layout_space, shifted_rect_y};
use iced::advanced::widget;
use iced::advanced::{Clipboard, Layout, Shell, mouse};
use iced::{Event, Rectangle, Renderer};

impl<'a, Message: Clone + 'a> ContextMenuLayer<'a, Message> {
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
        if let Event::Window(iced::window::Event::RedrawRequested(now)) = event {
            let animating = self.advance_motion(tree, *now);
            if animating {
                shell.request_redraw();
            }
        }
        if !self.open {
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

        let menu_slide = Self::menu_slide_y(tree);
        let sub_slide = Self::submenu_slide_y(tree);
        let submenu_active = self.built_submenu_key.is_some() && Self::submenu_layout_active(tree);

        if submenu_active
            && let (Some(submenu_tree), Some(submenu_layout)) =
                (tree.children.get_mut(2), submenu_layout)
        {
            let cursor_sub = cursor_in_layout_space(cursor, sub_slide);
            self.submenu.as_widget_mut().update(
                submenu_tree,
                event,
                submenu_layout,
                cursor_sub,
                renderer,
                clipboard,
                shell,
                &viewport,
            );
            if shell.is_event_captured() {
                return;
            }
        }

        let cursor_menu = cursor_in_layout_space(cursor, menu_slide);
        self.menu.as_widget_mut().update(
            &mut tree.children[1],
            event,
            menu_layout,
            cursor_menu,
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
            shifted_rect_y(menu_layout.bounds(), menu_slide).contains(position)
                || (submenu_active
                    && submenu_layout
                        .is_some_and(|l| shifted_rect_y(l.bounds(), sub_slide).contains(position)))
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

    pub(super) fn mouse_interaction_layer(
        &self,
        tree: &widget::Tree,
        layout: Layout<'_>,
        cursor: mouse::Cursor,
        viewport: &Rectangle,
        renderer: &Renderer,
    ) -> mouse::Interaction {
        if !self.open {
            return mouse::Interaction::None;
        }
        let mut layouts = layout.children();
        let _backdrop = layouts.next();
        let Some(menu_layout) = layouts.next() else {
            return mouse::Interaction::None;
        };
        let menu_slide = Self::menu_slide_y(tree);
        let sub_slide = Self::submenu_slide_y(tree);
        let submenu_active = self.built_submenu_key.is_some() && Self::submenu_layout_active(tree);

        if submenu_active
            && let (Some(submenu_tree), Some(submenu_layout)) =
                (tree.children.get(2), layouts.next())
            && cursor.is_over(shifted_rect_y(submenu_layout.bounds(), sub_slide))
        {
            let cursor_sub = cursor_in_layout_space(cursor, sub_slide);
            return self.submenu.as_widget().mouse_interaction(
                submenu_tree,
                submenu_layout,
                cursor_sub,
                viewport,
                renderer,
            );
        }
        if cursor.is_over(shifted_rect_y(menu_layout.bounds(), menu_slide)) {
            return self.menu.as_widget().mouse_interaction(
                &tree.children[1],
                menu_layout,
                cursor_in_layout_space(cursor, menu_slide),
                viewport,
                renderer,
            );
        }
        mouse::Interaction::None
    }
}
