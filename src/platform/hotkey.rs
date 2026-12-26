//! Global quick-capture hotkey (`Ctrl+Alt+Space`) registration and events.

use std::sync::{Mutex, OnceLock};

use iced::Subscription;
use iced::futures::channel::mpsc;
use iced::futures::{SinkExt, StreamExt};

use crate::app::Message;

/// Shortcut shown in Settings and tray hints.
pub const QUICK_CAPTURE_SHORTCUT: &str = "Ctrl+Alt+Space";

static HOTKEY_TX: OnceLock<Mutex<Option<mpsc::UnboundedSender<()>>>> = OnceLock::new();

/// Stream of `Message::GlobalQuickCapture` produced by the system hotkey.
pub fn quick_capture_subscription() -> Subscription<Message> {
    Subscription::run(quick_capture_stream)
}

fn quick_capture_stream() -> impl iced::futures::Stream<Item = Message> + Send + 'static {
    iced::stream::channel(32, |mut output: mpsc::Sender<Message>| async move {
        let (sender, mut receiver) = mpsc::unbounded::<()>();
        if let Ok(mut slot) = HOTKEY_TX.get_or_init(|| Mutex::new(None)).lock() {
            *slot = Some(sender);
        }
        while receiver.next().await.is_some() {
            if output.send(Message::GlobalQuickCapture).await.is_err() {
                break;
            }
        }
    })
}

fn push_quick_capture() {
    if let Some(mutex) = HOTKEY_TX.get()
        && let Ok(slot) = mutex.lock()
        && let Some(sender) = slot.as_ref()
    {
        let _ = sender.unbounded_send(());
    }
}

#[cfg(windows)]
pub use self::windows::HotkeyService;

#[cfg(not(windows))]
pub use self::fallback::HotkeyService;

#[cfg(windows)]
mod windows {
    use std::sync::OnceLock;

    use global_hotkey::hotkey::{Code, HotKey, Modifiers};
    use global_hotkey::{GlobalHotKeyEvent, GlobalHotKeyManager, HotKeyState};

    use super::push_quick_capture;

    static HANDLER_INSTALLED: OnceLock<()> = OnceLock::new();

    /// Owns the OS hotkey registration; dropping it unregisters the shortcut.
    pub struct HotkeyService {
        manager: GlobalHotKeyManager,
        hotkey: HotKey,
        registered: bool,
    }

    impl HotkeyService {
        /// Creates the manager and registers the shortcut when `enabled`.
        /// Registration failures are reported by [`Self::set_enabled`].
        pub fn new(enabled: bool) -> Option<Self> {
            let manager = GlobalHotKeyManager::new().ok()?;
            install_handler();
            let hotkey = HotKey::new(Some(Modifiers::CONTROL | Modifiers::ALT), Code::Space);
            let mut service = Self {
                manager,
                hotkey,
                registered: false,
            };
            let _ = service.set_enabled(enabled);
            Some(service)
        }

        pub fn set_enabled(&mut self, enabled: bool) -> Result<(), String> {
            if enabled == self.registered {
                return Ok(());
            }
            if enabled {
                self.manager
                    .register(self.hotkey)
                    .map_err(|error| error.to_string())?;
            } else {
                self.manager
                    .unregister(self.hotkey)
                    .map_err(|error| error.to_string())?;
            }
            self.registered = enabled;
            Ok(())
        }

        pub fn is_registered(&self) -> bool {
            self.registered
        }
    }

    fn install_handler() {
        let _ = HANDLER_INSTALLED.get_or_init(|| {
            GlobalHotKeyEvent::set_event_handler(Some(|event: GlobalHotKeyEvent| {
                if event.state == HotKeyState::Pressed {
                    push_quick_capture();
                }
            }));
        });
    }
}

#[cfg(not(windows))]
mod fallback {
    pub struct HotkeyService;

    impl HotkeyService {
        pub fn new(_enabled: bool) -> Option<Self> {
            None
        }

        pub fn set_enabled(&mut self, _enabled: bool) -> Result<(), String> {
            Err("global hotkeys are only supported on Windows".to_owned())
        }

        pub fn is_registered(&self) -> bool {
            false
        }
    }
}
