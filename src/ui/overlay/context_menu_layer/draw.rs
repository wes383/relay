use super::*;
use iced::advanced::widget;
use iced::advanced::{Layout, mouse, renderer};
use iced::{Rectangle, Theme};

impl<Message: Clone> ContextMenuLayer<'_, Message> {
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
        if !self.closing {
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
        let menu_transform = overlay_transform(self.progress);
        if self.progress >= 0.999 {
            self.menu.as_widget().draw(
                &tree.children[1],
                renderer,
                theme,
                style,
                menu_layout,
                cursor,
                viewport,
            );
        } else {
            renderer.with_transformation(menu_transform, |renderer| {
                self.menu.as_widget().draw(
                    &tree.children[1],
                    renderer,
                    theme,
                    style,
                    menu_layout,
                    cursor,
                    viewport,
                );
            });
        }
        if let (Some(submenu), Some(submenu_tree), Some(submenu_layout)) =
            (self.submenu.as_ref(), tree.children.get(2), layouts.next())
        {
            if self.progress >= 0.999 {
                submenu.as_widget().draw(
                    submenu_tree,
                    renderer,
                    theme,
                    style,
                    submenu_layout,
                    cursor,
                    viewport,
                );
            } else {
                let submenu_transform = overlay_transform(self.progress);
                renderer.with_transformation(submenu_transform, |renderer| {
                    submenu.as_widget().draw(
                        submenu_tree,
                        renderer,
                        theme,
                        style,
                        submenu_layout,
                        cursor,
                        viewport,
                    );
                });
            }
        }
    }
}
