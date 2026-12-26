use super::{Anchored, MotionState};
use crate::theme;
use iced::advanced::widget;

impl<'a, Message: Clone + 'a> Anchored<'a, Message> {
    /// Rebuilds the popup with `theme::faded` at `value` and diffs its subtree
    /// whenever the widget-owned motion value changed. Does not advance motion.
    pub(super) fn sync_popup(&mut self, tree: &mut widget::Tree, value: f32) {
        if (self.built_value - value).abs() <= 1.0e-4 {
            return;
        }
        let palette = theme::faded(&self.base_palette, value);
        self.popup = (self.popup_builder)(&palette);
        self.built_value = value;
        tree.children[1].diff(self.popup.as_widget());
    }

    pub(super) fn sync_popup_from_state(&mut self, tree: &mut widget::Tree) {
        let value = tree.state.downcast_ref::<MotionState>().value();
        self.sync_popup(tree, value);
    }

    pub(super) fn advance_motion(
        &mut self,
        tree: &mut widget::Tree,
        now: std::time::Instant,
    ) -> bool {
        let value = {
            let state = tree.state.downcast_mut::<MotionState>();
            state.advance(self.open, self.duration, self.close_duration, now);
            state.value()
        };
        self.sync_popup(tree, value);
        tree.state
            .downcast_ref::<MotionState>()
            .progress
            .is_animating()
    }
}
