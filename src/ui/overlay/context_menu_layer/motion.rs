use super::ContextMenuLayer;
use crate::logic::animation::{
    MENU_CLOSE_DURATION, MENU_DURATION, MotionValue, SUBMENU_CLOSE_DURATION, SUBMENU_DURATION,
    overlay_slide_offset,
};
use crate::theme;
use iced::advanced::widget;
use iced::widget::space;
use std::time::Instant;

#[derive(Debug)]
pub(super) struct ContextMenuMotion {
    pub menu: MotionValue,
    pub submenu: MotionValue,
    pub active_submenu: Option<u8>,
    pub active_submenu_offset: f32,
    /// Whether the cached layout currently contains a positioned submenu node
    /// matching `self.submenu` (never a placeholder `space()` node).
    pub layout_has_submenu: bool,
}

impl ContextMenuMotion {
    pub fn new(submenu_key: Option<u8>, submenu_offset: f32) -> Self {
        Self {
            menu: MotionValue::new(0.0),
            submenu: MotionValue::new(0.0),
            active_submenu: submenu_key,
            active_submenu_offset: submenu_offset,
            layout_has_submenu: false,
        }
    }
}

impl<'a, Message: Clone + 'a> ContextMenuLayer<'a, Message> {
    pub(super) fn advance_motion(&mut self, tree: &mut widget::Tree, now: Instant) -> bool {
        let animating = {
            let motion = tree.state.downcast_mut::<ContextMenuMotion>();
            motion
                .menu
                .advance(self.open, MENU_DURATION, MENU_CLOSE_DURATION, now);
            motion.submenu.advance(
                self.open && self.submenu_key.is_some(),
                SUBMENU_DURATION,
                SUBMENU_CLOSE_DURATION,
                now,
            );
            if let Some(key) = self.submenu_key {
                motion.active_submenu = Some(key);
                motion.active_submenu_offset = self.submenu_offset;
            } else if motion.submenu.value <= 0.0 && !motion.submenu.is_animating() {
                motion.active_submenu = None;
            }
            motion.menu.is_animating() || motion.submenu.is_animating()
        };
        self.sync_elements(tree);
        animating
    }

    /// Syncs submenu targets and widget content before laying out children so
    /// the cached layout node always matches the mounted submenu widget.
    pub(super) fn prepare_layout(&mut self, tree: &mut widget::Tree) -> (Option<u8>, f32) {
        if let Some(key) = self.submenu_key {
            let motion = tree.state.downcast_mut::<ContextMenuMotion>();
            motion.active_submenu = Some(key);
            motion.active_submenu_offset = self.submenu_offset;
        }
        self.sync_elements(tree);
        let motion = tree.state.downcast_mut::<ContextMenuMotion>();
        motion.layout_has_submenu = motion.active_submenu.is_some();
        (motion.active_submenu, motion.active_submenu_offset)
    }

    pub(super) fn submenu_layout_active(tree: &widget::Tree) -> bool {
        tree.state
            .downcast_ref::<ContextMenuMotion>()
            .layout_has_submenu
    }

    pub(super) fn sync_elements(&mut self, tree: &mut widget::Tree) {
        let (menu_v, sub_v, active_key) = {
            let motion = tree.state.downcast_ref::<ContextMenuMotion>();
            (
                motion.menu.value,
                motion.submenu.value,
                motion.active_submenu,
            )
        };
        self.sync_elements_with(tree, menu_v, sub_v, active_key);
    }

    fn sync_elements_with(
        &mut self,
        tree: &mut widget::Tree,
        menu_v: f32,
        sub_v: f32,
        active_key: Option<u8>,
    ) {
        if (self.built_menu_value - menu_v).abs() > 1.0e-4 {
            self.menu = (self.build_menu)(&theme::faded(&self.base_palette, menu_v));
            self.built_menu_value = menu_v;
            tree.children[1].diff(self.menu.as_widget());
        }
        match active_key {
            Some(key) => {
                if self.built_submenu_key != Some(key)
                    || (self.built_submenu_value - sub_v).abs() > 1.0e-4
                {
                    let palette = theme::faded(&self.base_palette, sub_v);
                    self.submenu = (self.build_submenu)(key, &palette);
                    self.built_submenu_key = Some(key);
                    self.built_submenu_value = sub_v;
                    tree.children[2].diff(self.submenu.as_widget());
                }
            }
            None => {
                if self.built_submenu_key.is_some() {
                    self.submenu = space().into();
                    self.built_submenu_key = None;
                    self.built_submenu_value = 0.0;
                    tree.children[2].diff(self.submenu.as_widget());
                }
            }
        }
    }

    pub(super) fn menu_slide_y(tree: &widget::Tree) -> f32 {
        overlay_slide_offset(
            tree.state.downcast_ref::<ContextMenuMotion>().menu.value,
            false,
            crate::logic::animation::OVERLAY_SLIDE,
        )
    }

    pub(super) fn submenu_slide_y(tree: &widget::Tree) -> f32 {
        overlay_slide_offset(
            tree.state.downcast_ref::<ContextMenuMotion>().submenu.value,
            false,
            crate::logic::animation::OVERLAY_SLIDE,
        )
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::theme::palette;
    use iced::Point;
    use iced::advanced::widget::Widget;
    use iced::widget::space;

    fn layer_with_submenu(
        submenu_key: Option<u8>,
        submenu_offset: f32,
    ) -> ContextMenuLayer<'static, ()> {
        ContextMenuLayer {
            backdrop: space().into(),
            menu: space().into(),
            submenu: space().into(),
            build_menu: Box::new(|_| space().into()),
            build_submenu: Box::new(|_, _| space().into()),
            base_palette: palette(false),
            anchor: Point::new(0.0, 0.0),
            placement: crate::logic::context_menu::MenuPlacement::Pointer,
            submenu_key,
            submenu_offset,
            built_menu_value: 0.0,
            built_submenu_value: 0.0,
            built_submenu_key: submenu_key,
            open: true,
        }
    }

    #[test]
    fn layout_prep_syncs_submenu_state_before_children_are_laid_out() {
        let layer_a = layer_with_submenu(None, 0.0);
        let widget_a: &dyn Widget<(), iced::Theme, iced::Renderer> = &layer_a;
        let mut tree = widget::Tree::new(widget_a);
        assert!(!ContextMenuLayer::<()>::submenu_layout_active(&tree));

        let mut layer_b = layer_with_submenu(Some(1), 30.0);
        layer_b.diff(&mut tree);
        let (active, offset) = layer_b.prepare_layout(&mut tree);
        assert_eq!(active, Some(1));
        assert_eq!(offset, 30.0);
        assert_eq!(layer_b.built_submenu_key, Some(1));
        assert!(ContextMenuLayer::<()>::submenu_layout_active(&tree));
    }
}
