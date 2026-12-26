use super::*;
use crate::ui::overlay::anchored::cursor_in_layout_space;
use iced::advanced::widget;
use iced::advanced::{Layout, mouse, renderer};
use iced::{Rectangle, Theme, Transformation};

impl<'a, Message: Clone + 'a> ContextMenuLayer<'a, Message> {
    // Mirrors the Widget trait method signature, delegated from the trait impl.
    #[allow(clippy::too_many_arguments)]
    pub(super) fn draw_layer(
        &self,
        tree: &widget::Tree,
        renderer: &mut Renderer,
        theme: &Theme,
        style: &renderer::Style,
        layout: Layout<'_>,
        cursor: mouse::Cursor,
        viewport: &Rectangle,
    ) {
        let mut layouts = layout.children();
        let Some(backdrop_layout) = layouts.next() else {
            return;
        };
        let Some(menu_layout) = layouts.next() else {
            return;
        };
        if self.open {
            self.backdrop.as_widget().draw(
                &tree.children[0],
                renderer,
                theme,
                style,
                backdrop_layout,
                cursor,
                viewport,
            );
        }

        let menu_slide = Self::menu_slide_y(tree);
        let menu_cursor = cursor_in_layout_space(cursor, menu_slide);
        if menu_slide.abs() < 1.0e-3 {
            self.menu.as_widget().draw(
                &tree.children[1],
                renderer,
                theme,
                style,
                menu_layout,
                menu_cursor,
                viewport,
            );
        } else {
            renderer.with_transformation(Transformation::translate(0.0, menu_slide), |renderer| {
                self.menu.as_widget().draw(
                    &tree.children[1],
                    renderer,
                    theme,
                    style,
                    menu_layout,
                    menu_cursor,
                    viewport,
                );
            });
        }

        let submenu_active = self.built_submenu_key.is_some() && Self::submenu_layout_active(tree);
        if submenu_active
            && let (Some(submenu_tree), Some(submenu_layout)) =
                (tree.children.get(2), layouts.next())
        {
            let sub_slide = Self::submenu_slide_y(tree);
            let sub_cursor = cursor_in_layout_space(cursor, sub_slide);
            if sub_slide.abs() < 1.0e-3 {
                self.submenu.as_widget().draw(
                    submenu_tree,
                    renderer,
                    theme,
                    style,
                    submenu_layout,
                    sub_cursor,
                    viewport,
                );
            } else {
                renderer.with_transformation(
                    Transformation::translate(0.0, sub_slide),
                    |renderer| {
                        self.submenu.as_widget().draw(
                            submenu_tree,
                            renderer,
                            theme,
                            style,
                            submenu_layout,
                            sub_cursor,
                            viewport,
                        );
                    },
                );
            }
        }
    }
}
