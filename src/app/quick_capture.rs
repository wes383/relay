//! Small always-on-top quick-capture window opened by the global hotkey or tray.

use iced::widget::{Id, operation};
use iced::{Event, Size, Task, event, window};

use super::{Message, QuickAddState, RelayApp};
use crate::logic::quick_add::{build_quick_add_draft, default_quick_add_list_id};
use crate::logic::task_mutations::create_task_in_place;
use crate::logic::workspace_data::new_id;

pub const QUICK_CAPTURE_INPUT_ID: &str = "quick-capture-input";
/// Transparent margin around the rounded panel so its own shadow stays inside
/// the window bounds instead of being clipped.
pub const QUICK_CAPTURE_SHADOW_MARGIN: f32 = 16.0;
const PANEL_WIDTH: f32 = 544.0;
const PANEL_HEIGHT: f32 = 180.0;
const WINDOW_WIDTH: f32 = PANEL_WIDTH + QUICK_CAPTURE_SHADOW_MARGIN * 2.0;
const WINDOW_HEIGHT: f32 = PANEL_HEIGHT + QUICK_CAPTURE_SHADOW_MARGIN * 2.0;

pub fn quick_capture_input_id() -> Id {
    Id::new(QUICK_CAPTURE_INPUT_ID)
}

pub(super) fn focus_event(
    event: Event,
    _status: event::Status,
    window: window::Id,
) -> Option<Message> {
    match event {
        Event::Window(window::Event::Focused) => Some(Message::QuickCaptureFocusChanged {
            window,
            focused: true,
        }),
        Event::Window(window::Event::Unfocused) => Some(Message::QuickCaptureFocusChanged {
            window,
            focused: false,
        }),
        _ => None,
    }
}

#[derive(Default)]
pub(crate) struct QuickCaptureState {
    pub(super) window: Option<window::Id>,
    pub(super) add: Option<QuickAddState>,
    /// The capture window has received focus at least once since opening.
    /// Blur before the first focus (startup activation races) must not close it.
    focused: bool,
}

impl RelayApp {
    #[cfg(test)]
    pub(crate) fn quick_capture_window_id(&self) -> Option<window::Id> {
        self.quick_capture.window
    }

    pub(crate) fn is_quick_capture_window(&self, id: window::Id) -> bool {
        self.quick_capture.window == Some(id)
    }

    pub(crate) fn quick_capture_add(&self) -> Option<&QuickAddState> {
        self.quick_capture.add.as_ref()
    }

    /// Opens the compact capture window, or focuses it when already open.
    pub(super) fn open_quick_capture_window(&mut self) -> Task<Message> {
        if let Some(id) = self.quick_capture.window {
            return Task::batch([
                window::gain_focus(id),
                operation::focus(quick_capture_input_id()),
            ]);
        }
        let parsed = self.parse_quick_add_input("");
        let default_list_id =
            default_quick_add_list_id(self.active_list_id.as_deref(), &self.data.lists);
        self.quick_capture.add = Some(QuickAddState::new(String::new(), parsed, default_list_id));
        self.quick_capture.focused = false;
        let (id, open_task) = window::open(self.quick_capture_window_settings());
        self.quick_capture.window = Some(id);
        open_task.map(move |_| Message::QuickCaptureWindowOpened(id))
    }

    pub(super) fn quick_capture_window_settings(&self) -> window::Settings {
        window::Settings {
            size: Size::new(WINDOW_WIDTH, WINDOW_HEIGHT),
            position: window::Position::Centered,
            resizable: false,
            minimizable: false,
            decorations: false,
            transparent: true,
            level: window::Level::AlwaysOnTop,
            icon: crate::theme::window_icon(),
            platform_specific: window::settings::PlatformSpecific {
                undecorated_shadow: false,
                corner_preference: window::settings::platform::CornerPreference::DoNotRound,
                ..window::settings::PlatformSpecific::default()
            },
            ..window::Settings::default()
        }
    }

    pub(super) fn handle_quick_capture_focus(
        &mut self,
        window: window::Id,
        focused: bool,
    ) -> Task<Message> {
        if self.quick_capture.window != Some(window) {
            return Task::none();
        }
        if focused {
            self.quick_capture.focused = true;
            return Task::none();
        }
        if self.quick_capture.focused {
            return self.close_quick_capture_window();
        }
        Task::none()
    }

    pub(super) fn on_quick_capture_window_opened(&mut self, id: window::Id) -> Task<Message> {
        if self.quick_capture.window == Some(id) {
            // Windows can deny initial foreground activation to a newly created
            // window (for example when the main window is already active), which
            // leaves the popup visible but unfocused so clicking outside never
            // produces an Unfocused event. Explicitly activate it once it exists.
            Task::batch([
                window::gain_focus(id),
                operation::focus(quick_capture_input_id()),
            ])
        } else {
            Task::none()
        }
    }

    pub(super) fn on_quick_capture_input(&mut self, input: String) -> Task<Message> {
        let Some(state) = self.quick_capture.add.as_ref() else {
            return Task::none();
        };
        if state.input == input {
            return Task::none();
        }
        let parsed = self.parse_quick_add_input(&input);
        if let Some(state) = self.quick_capture.add.as_mut() {
            state.input = input;
            state.parsed = parsed;
        }
        Task::none()
    }

    pub(super) fn submit_quick_capture(&mut self) -> Task<Message> {
        let Some(state) = self.quick_capture.add.as_ref() else {
            return Task::none();
        };
        let input = state.input.clone();
        let default_list_id = state.default_list_id().to_owned();
        let parsed = self.parse_quick_add_input(&input);
        let draft = build_quick_add_draft(&parsed, &default_list_id, &self.data.lists, &self.today);
        let Some(draft) = draft else {
            if let Some(state) = self.quick_capture.add.as_mut() {
                state.parsed = parsed;
            }
            return Task::none();
        };
        let now = self.now_millis();
        create_task_in_place(&mut self.data, new_id("task"), draft, now);
        self.mark_dirty();
        self.close_quick_capture_window()
    }

    pub(super) fn close_quick_capture_window(&mut self) -> Task<Message> {
        let window = self.quick_capture.window.take();
        self.quick_capture.add = None;
        self.quick_capture.focused = false;
        match window {
            Some(id) => window::close(id),
            None => Task::none(),
        }
    }

    pub(super) fn on_quick_capture_window_closed(&mut self, id: window::Id) {
        if self.quick_capture.window == Some(id) {
            self.quick_capture.window = None;
            self.quick_capture.add = None;
            self.quick_capture.focused = false;
        }
    }

    pub(super) fn handle_window_close_requested(&mut self, id: window::Id) -> Task<Message> {
        if self.quick_capture.window == Some(id) {
            return self.close_quick_capture_window();
        }
        self.handle_close_requested()
    }

    pub(super) fn handle_window_escape(
        &mut self,
        window: window::Id,
        widget_handled: bool,
    ) -> Task<Message> {
        if self.quick_capture.window == Some(window) {
            if self.ime_state.blocks_escape(self.now_millis()) {
                return Task::none();
            }
            return self.close_quick_capture_window();
        }
        self.handle_escape_key(widget_handled)
    }

    pub(super) fn refresh_quick_capture_parse(&mut self) {
        let Some(input) = self
            .quick_capture
            .add
            .as_ref()
            .map(|state| state.input.clone())
        else {
            return;
        };
        let parsed = self.parse_quick_add_input(&input);
        if let Some(state) = self.quick_capture.add.as_mut() {
            state.parsed = parsed;
        }
    }
}
