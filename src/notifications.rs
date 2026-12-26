//! System notifications for due reminders and notification-click activation.
//!
//! On Windows, toasts are shown through `tauri-winrt-notification` on a
//! short-lived worker thread under the `Relay.Desktop` AppUserModelID (registered
//! under `HKCU\Software\Classes\AppUserModelId` so unpackaged builds can post
//! toasts). Clicking a toast queues the attached task id; the Iced subscription
//! from [`activation_subscription`] forwards it to the app as
//! [`Message::NotificationActivated`].

use std::path::{Path, PathBuf};
use std::sync::{Mutex, OnceLock};

use iced::Subscription;
use iced::futures::channel::mpsc;
use iced::futures::{SinkExt, StreamExt};

use crate::app::Message;

/// Toast payload prepared from a due reminder by the app layer.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ReminderNotification {
    pub task_id: String,
    pub title: String,
    /// Localized headline such as "Due now" or "Due in 15 minutes".
    pub status: String,
    /// Localized due date + time, e.g. "12月26日 09:30".
    pub due: String,
}

static ACTIVATION_TX: OnceLock<Mutex<Option<mpsc::UnboundedSender<String>>>> = OnceLock::new();

/// Stream of `Message::NotificationActivated(task_id)` produced by toast clicks.
pub fn activation_subscription() -> Subscription<Message> {
    Subscription::run(activation_stream)
}

fn activation_stream() -> impl iced::futures::Stream<Item = Message> + Send + 'static {
    iced::stream::channel(32, |mut output: mpsc::Sender<Message>| async move {
        let (sender, mut receiver) = mpsc::unbounded::<String>();
        if let Ok(mut slot) = ACTIVATION_TX.get_or_init(|| Mutex::new(None)).lock() {
            *slot = Some(sender);
        }
        while let Some(task_id) = receiver.next().await {
            if output
                .send(Message::NotificationActivated(task_id))
                .await
                .is_err()
            {
                break;
            }
        }
    })
}

/// Queues a toast click for the app subscription (called from the WinRT callback).
fn push_activation(task_id: String) {
    if let Some(mutex) = ACTIVATION_TX.get()
        && let Ok(slot) = mutex.lock()
        && let Some(sender) = slot.as_ref()
    {
        let _ = sender.unbounded_send(task_id);
    }
}

/// Writes a content-addressed notification icon PNG beside the state file
/// (best effort) so the Windows toast can show the current app icon via the
/// AUMID `IconUri` registry value. The filename includes a fingerprint of the
/// PNG bytes so a redesigned icon is never masked by Windows' image cache or
/// by a stale `notification-icon.png` written by an older build.
pub fn ensure_notification_icon(storage_path: Option<&Path>) -> Option<PathBuf> {
    let dir = storage_path?.parent()?;
    std::fs::create_dir_all(dir).ok()?;
    let png = notification_icon_png()?;
    let path = dir.join(format!(
        "notification-icon-{:016x}.png",
        icon_fingerprint(&png)
    ));
    if std::fs::read(&path).ok().as_deref() != Some(png.as_slice()) {
        std::fs::write(&path, &png).ok()?;
    }
    remove_stale_notification_icons(dir, &path);
    Some(path)
}

fn notification_icon_png() -> Option<Vec<u8>> {
    let mut bytes = Vec::new();
    {
        let mut encoder = png::Encoder::new(
            &mut bytes,
            crate::theme::ICON_PIXELS,
            crate::theme::ICON_PIXELS,
        );
        encoder.set_color(png::ColorType::Rgba);
        encoder.set_depth(png::BitDepth::Eight);
        let mut writer = encoder.write_header().ok()?;
        writer
            .write_image_data(crate::theme::ICON_PIXELS_RGBA)
            .ok()?;
    }
    Some(bytes)
}

fn icon_fingerprint(bytes: &[u8]) -> u64 {
    let mut hash = 0xcbf2_9ce4_8422_2325u64;
    for &byte in bytes {
        hash ^= u64::from(byte);
        hash = hash.wrapping_mul(0x0000_0100_0000_01b3);
    }
    hash
}

fn remove_stale_notification_icons(dir: &Path, keep: &Path) {
    let Ok(entries) = std::fs::read_dir(dir) else {
        return;
    };
    for entry in entries.flatten() {
        let path = entry.path();
        if path == keep {
            continue;
        }
        let Some(name) = path.file_name().and_then(|name| name.to_str()) else {
            continue;
        };
        if name.starts_with("notification-icon") && name.ends_with(".png") {
            let _ = std::fs::remove_file(path);
        }
    }
}

/// Shows a reminder toast on a background thread; failures are ignored because
/// reminders must never block or crash the UI.
pub fn show_reminder(notification: ReminderNotification, icon_path: Option<PathBuf>) {
    let _ = std::thread::Builder::new()
        .name("relay-reminder-toast".to_owned())
        .spawn(move || deliver(notification, icon_path));
}

#[cfg(windows)]
fn deliver(notification: ReminderNotification, icon_path: Option<PathBuf>) {
    windows::show(&notification, icon_path.as_deref());
}

#[cfg(not(windows))]
fn deliver(_notification: ReminderNotification, _icon_path: Option<PathBuf>) {}

#[cfg(windows)]
mod windows {
    use std::path::Path;
    use std::sync::OnceLock;

    use tauri_winrt_notification::{Duration, IconCrop, Toast};
    use winreg::RegKey;
    use winreg::enums::HKEY_CURRENT_USER;

    use super::{ReminderNotification, push_activation};

    const APP_USER_MODEL_ID: &str = "Relay.Desktop";
    static REGISTERED: OnceLock<bool> = OnceLock::new();

    pub(super) fn show(notification: &ReminderNotification, icon_path: Option<&Path>) {
        let registered = *REGISTERED.get_or_init(|| register_app(icon_path));
        let app_id = if registered {
            APP_USER_MODEL_ID
        } else {
            Toast::POWERSHELL_APP_ID
        };
        let task_id = notification.task_id.clone();
        let mut toast = Toast::new(app_id)
            .title(&notification.title)
            .text1(&notification.status)
            .text2(&notification.due)
            .duration(Duration::Long)
            .launch(&notification.task_id)
            .on_activated({
                let task_id = task_id.clone();
                move |_| {
                    push_activation(task_id.clone());
                    Ok(())
                }
            });
        if let Some(path) = icon_path.filter(|path| path.is_absolute() && path.exists()) {
            toast = toast.icon(path, IconCrop::Square, "Relay");
        }
        let _ = toast.show();
    }

    fn register_app(icon_path: Option<&Path>) -> bool {
        let Ok(hkcu) = RegKey::predef(HKEY_CURRENT_USER)
            .create_subkey("Software\\Classes\\AppUserModelId\\Relay.Desktop")
        else {
            return false;
        };
        let (key, _) = hkcu;
        let mut ok = key.set_value("DisplayName", &"Relay").is_ok();
        let _ = key.set_value("IconBackgroundColor", &"0");
        if let Some(path) = icon_path.filter(|path| path.exists())
            && let Some(text) = path.to_str()
        {
            ok = key.set_value("IconUri", &text).is_ok() || ok;
        }
        ok
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use iced::futures::executor::block_on;

    #[test]
    fn activation_subscription_forwards_clicked_task_ids() {
        let mut stream = Box::pin(activation_stream());
        let received = std::thread::spawn(move || block_on(async move { stream.next().await }));
        // The stream registers its sender on first poll; wait until it is ready.
        for _ in 0..200 {
            if ACTIVATION_TX
                .get()
                .and_then(|mutex| mutex.lock().ok())
                .is_some_and(|slot| slot.is_some())
            {
                break;
            }
            std::thread::sleep(std::time::Duration::from_millis(5));
        }
        push_activation("task-42".to_string());
        let message = match received.join() {
            Ok(Some(message)) => message,
            _ => panic!("activation message"),
        };
        assert!(matches!(
            message,
            Message::NotificationActivated(ref id) if id == "task-42"
        ));
    }

    #[test]
    fn notification_icon_is_written_as_png_next_to_state_file() {
        let dir = tempfile::tempdir().expect("tempdir");
        let state_path = dir.path().join("Relay").join("state.json");
        let legacy = dir.path().join("Relay").join("notification-icon.png");
        std::fs::create_dir_all(legacy.parent().unwrap()).expect("create dir");
        std::fs::write(&legacy, b"old icon").expect("write legacy icon");

        let icon = ensure_notification_icon(Some(&state_path)).expect("icon path");
        let name = icon.file_name().unwrap().to_str().unwrap();
        assert!(name.starts_with("notification-icon-"));
        assert!(name.ends_with(".png"));
        assert!(!legacy.exists(), "stale legacy icon is cleaned up");
        let bytes = std::fs::read(&icon).expect("icon readable");
        assert_eq!(&bytes[..8], b"\x89PNG\r\n\x1a\n");

        std::fs::write(&icon, b"stale").expect("corrupt cached icon");
        let repaired = ensure_notification_icon(Some(&state_path)).expect("icon path");
        assert_eq!(repaired, icon, "same content keeps the same fingerprint");
        assert_eq!(std::fs::read(&repaired).unwrap(), bytes);
        assert!(ensure_notification_icon(None).is_none());
    }
}
