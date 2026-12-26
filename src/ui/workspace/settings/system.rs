//! Settings rows for tray/close behaviour, autostart, global hotkey, and data transfer.

use super::*;
use crate::strings::SettingsMessages;
use crate::ui::controls::{ButtonSize, ButtonVariant, button, checkbox_only};

pub(in crate::ui::workspace::settings) fn system_rows<'a>(
    app: &'a RelayApp,
    ms: &SettingsMessages,
    row_padding_x: f32,
    p: &Palette,
) -> Vec<Element<'a, Message>> {
    let close_to_tray = checkbox_only(
        app.settings.close_to_tray,
        Message::SettingsSetCloseToTray,
        p,
    );
    let autostart = checkbox_only(app.autostart_enabled(), Message::SettingsSetAutostart, p);
    let quick_capture = checkbox_only(
        app.settings.global_quick_capture,
        Message::SettingsSetGlobalQuickCapture,
        p,
    );
    let export = button(
        ms.export_action,
        ButtonVariant::Outline,
        ButtonSize::Sm,
        Some(Message::ExportRequested),
        p,
    );
    let import = button(
        ms.import_action,
        ButtonVariant::Outline,
        ButtonSize::Sm,
        Some(Message::ImportRequested),
        p,
    );
    vec![
        divider(p),
        setting_row(ms.close_to_tray, close_to_tray, row_padding_x, p),
        divider(p),
        setting_row(ms.launch_at_startup, autostart, row_padding_x, p),
        divider(p),
        setting_row(ms.global_quick_capture, quick_capture, row_padding_x, p),
        divider(p),
        setting_row(ms.export_data, export, row_padding_x, p),
        divider(p),
        setting_row(ms.import_data, import, row_padding_x, p),
    ]
}
