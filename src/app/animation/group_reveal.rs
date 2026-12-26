use super::AnimationState;
use super::types::Transition;
use crate::logic::animation::{Curve, GROUP_REVEAL_CLOSE_DURATION, GROUP_REVEAL_DURATION};
use std::time::Instant;

impl AnimationState {
    pub(in crate::app::animation) fn advance_group_reveals(&mut self, now: Instant) {
        for transition in self.group_reveals.values_mut() {
            transition.advance(now);
        }
    }
    pub(in crate::app) fn set_group_reveal(
        &mut self,
        group_id: &str,
        was_expanded: bool,
        expanded: bool,
        now: Instant,
    ) {
        let target = if expanded { 1.0 } else { 0.0 };
        let transition = self
            .group_reveals
            .entry(group_id.to_owned())
            .or_insert_with(|| Transition::new(if was_expanded { 1.0 } else { 0.0 }));
        let duration = if expanded {
            GROUP_REVEAL_DURATION
        } else {
            GROUP_REVEAL_CLOSE_DURATION
        };
        transition.sync(target, now, duration, Curve::Sidebar);
    }

    pub(in crate::app) fn set_group_reveal_instant(&mut self, group_id: &str, expanded: bool) {
        self.group_reveals.remove(group_id);
        self.group_reveals.insert(
            group_id.to_owned(),
            Transition::new(if expanded { 1.0 } else { 0.0 }),
        );
    }

    pub(in crate::app) fn clear_group_reveals(&mut self) {
        self.group_reveals.clear();
    }

    pub(in crate::app) fn group_reveal_value(&self, group_id: &str) -> Option<f32> {
        self.group_reveals.get(group_id).map(|t| t.value)
    }
}
