//! Overlay dismissal policies, Escape detection, and focus restoration.

use iced::keyboard::key::Named;
use iced::widget::{Id, operation};
use iced::{Event, Task, keyboard};

/// Controls which implicit gestures may dismiss an overlay.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct DismissPolicy {
    pub escape: bool,
    pub backdrop: bool,
}

impl DismissPolicy {
    /// Escape and backdrop click both dismiss the overlay.
    pub const ALLOW: Self = Self {
        escape: true,
        backdrop: true,
    };

    /// Only an explicit action inside the overlay may dismiss it.
    pub const LOCKED: Self = Self {
        escape: false,
        backdrop: false,
    };

    pub const fn allows_escape(self) -> bool {
        self.escape
    }

    pub const fn allows_backdrop(self) -> bool {
        self.backdrop
    }
}

/// Returns true when `key` is the Escape key.
pub fn is_escape_key(key: &keyboard::Key) -> bool {
    matches!(key, keyboard::Key::Named(Named::Escape))
}

/// Returns true when an iced event is an Escape key press.
pub fn is_escape(event: &Event) -> bool {
    matches!(
        event,
        Event::Keyboard(keyboard::Event::KeyPressed { key, .. }) if is_escape_key(key)
    )
}

/// Remembers the widget that should regain focus when an overlay closes.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct FocusReturn {
    previous: Option<Id>,
}

impl FocusReturn {
    pub fn new(previous: Option<Id>) -> Self {
        Self { previous }
    }

    pub fn from_id(id: Id) -> Self {
        Self { previous: Some(id) }
    }

    pub fn previous(&self) -> Option<&Id> {
        self.previous.as_ref()
    }

    /// Builds the task that focuses the remembered widget, if any.
    pub fn restore<Message: 'static>(&self) -> Task<Message> {
        match &self.previous {
            Some(id) => operation::focus(id.clone()),
            None => Task::none(),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn escape_matches_only_the_escape_key() {
        assert!(is_escape_key(&keyboard::Key::Named(Named::Escape)));
        assert!(!is_escape_key(&keyboard::Key::Named(Named::Enter)));
        assert!(!is_escape_key(&keyboard::Key::Character("x".into())));
    }

    #[test]
    fn dismiss_policy_exposes_each_gesture() {
        assert!(DismissPolicy::ALLOW.allows_escape());
        assert!(DismissPolicy::ALLOW.allows_backdrop());
        assert!(!DismissPolicy::LOCKED.allows_escape());
        assert!(!DismissPolicy::LOCKED.allows_backdrop());
    }

    #[test]
    fn focus_return_keeps_the_previous_widget() {
        let id = Id::new("gallery-search");
        let first = FocusReturn::from_id(id.clone());
        assert_eq!(first.previous(), Some(&id));
        assert_eq!(FocusReturn::new(Some(id.clone())), first);
        assert!(FocusReturn::default().previous().is_none());
    }
}
