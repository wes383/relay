//! System tray icon, localized context menu, and tray event subscription.

use std::sync::{Mutex, OnceLock};

use iced::Subscription;
use iced::futures::channel::mpsc;
use iced::futures::{SinkExt, StreamExt};

use crate::app::Message;

const MENU_OPEN: &str = "relay-tray-open";
const MENU_CAPTURE: &str = "relay-tray-capture";
const MENU_QUIT: &str = "relay-tray-quit";

static TRAY_TX: OnceLock<Mutex<Option<mpsc::UnboundedSender<Message>>>> = OnceLock::new();

/// Stream of tray click / menu messages (`TrayOpen`, `TrayQuickCapture`, `TrayQuit`).
pub fn subscription() -> Subscription<Message> {
    Subscription::run(tray_stream)
}

fn tray_stream() -> impl iced::futures::Stream<Item = Message> + Send + 'static {
    iced::stream::channel(32, |mut output: mpsc::Sender<Message>| async move {
        let (sender, mut receiver) = mpsc::unbounded::<Message>();
        if let Ok(mut slot) = TRAY_TX.get_or_init(|| Mutex::new(None)).lock() {
            *slot = Some(sender);
        }
        while let Some(message) = receiver.next().await {
            if output.send(message).await.is_err() {
                break;
            }
        }
    })
}

fn push_tray_message(message: Message) {
    if let Some(mutex) = TRAY_TX.get()
        && let Ok(slot) = mutex.lock()
        && let Some(sender) = slot.as_ref()
    {
        let _ = sender.unbounded_send(message);
    }
}

#[cfg(windows)]
pub use self::windows::TrayService;

#[cfg(not(windows))]
pub use self::fallback::TrayService;

#[cfg(windows)]
mod windows {
    use std::sync::{Arc, OnceLock};

    use tray_icon::menu::{Menu, MenuEvent, MenuEventHandler, MenuItem, PredefinedMenuItem};
    use tray_icon::{
        Icon, MouseButton, MouseButtonState, TrayIcon, TrayIconBuilder, TrayIconEvent,
    };

    use super::{MENU_CAPTURE, MENU_OPEN, MENU_QUIT, push_tray_message};
    use crate::app::Message;
    use crate::logic::i18n::Locale;
    use crate::strings::messages;
    use crate::theme;

    static HANDLERS_INSTALLED: OnceLock<()> = OnceLock::new();

    /// Owns the tray icon and its localized menu items.
    pub struct TrayService {
        tray: TrayIcon,
        open_item: MenuItem,
        capture_item: MenuItem,
        quit_item: MenuItem,
    }

    impl TrayService {
        pub fn new(locale: Locale) -> Option<Self> {
            let m = messages(locale);
            let menu = Menu::new();
            let open_item = MenuItem::with_id(MENU_OPEN, m.tray.open, true, None);
            let capture_item = MenuItem::with_id(MENU_CAPTURE, m.tray.quick_capture, true, None);
            let quit_item = MenuItem::with_id(MENU_QUIT, m.tray.quit, true, None);
            let separator = PredefinedMenuItem::separator();
            menu.append_items(&[&open_item, &capture_item, &separator, &quit_item])
                .ok()?;
            let icon = Icon::from_rgba(
                theme::ICON_PIXELS_RGBA.to_vec(),
                theme::ICON_PIXELS,
                theme::ICON_PIXELS,
            )
            .ok()?;
            let tray = TrayIconBuilder::new()
                .with_menu(Box::new(menu))
                .with_menu_on_left_click(false)
                .with_icon(icon)
                .with_tooltip(tooltip_text(locale, 0))
                .build()
                .ok()?;
            install_handlers();
            Some(Self {
                tray,
                open_item,
                capture_item,
                quit_item,
            })
        }

        pub fn sync_locale(&self, locale: Locale) {
            let m = messages(locale);
            self.open_item.set_text(m.tray.open);
            self.capture_item.set_text(m.tray.quick_capture);
            self.quit_item.set_text(m.tray.quit);
        }

        pub fn set_tooltip(&self, locale: Locale, today_count: usize) {
            let _ = self
                .tray
                .set_tooltip(Some(tooltip_text(locale, today_count)));
        }
    }

    fn tooltip_text(locale: Locale, today_count: usize) -> String {
        (messages(locale).tray.tooltip)(today_count)
    }

    fn install_handlers() {
        let _ = HANDLERS_INSTALLED.get_or_init(|| {
            let menu_handler: MenuEventHandler = Arc::new(|event: MenuEvent| {
                let message = match event.id.0.as_str() {
                    MENU_OPEN => Message::TrayOpen,
                    MENU_CAPTURE => Message::TrayQuickCapture,
                    MENU_QUIT => Message::TrayQuit,
                    _ => return,
                };
                push_tray_message(message);
            });
            MenuEvent::set_event_handler(Some(menu_handler));
            TrayIconEvent::set_event_handler(Some(|event: TrayIconEvent| {
                let open = matches!(
                    event,
                    TrayIconEvent::Click {
                        button: MouseButton::Left,
                        button_state: MouseButtonState::Up,
                        ..
                    } | TrayIconEvent::DoubleClick {
                        button: MouseButton::Left,
                        ..
                    }
                );
                if open {
                    push_tray_message(Message::TrayOpen);
                }
            }));
        });
    }
}

#[cfg(not(windows))]
mod fallback {
    use crate::logic::i18n::Locale;

    pub struct TrayService;

    impl TrayService {
        pub fn new(_locale: Locale) -> Option<Self> {
            None
        }

        pub fn sync_locale(&self, _locale: Locale) {}

        pub fn set_tooltip(&self, _locale: Locale, _today_count: usize) {}
    }
}
