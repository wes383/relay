//! Input gating while boot is pending or blocking modal states are active.

use super::{Message, RelayApp};

impl RelayApp {
    pub(super) fn gate_allows(&self, message: &Message) -> bool {
        if !self.bootstrapped {
            return super::window_chrome::gate_allowed(message)
                || matches!(
                    message,
                    Message::SystemTheme(_)
                        | Message::WindowResized(_)
                        | Message::InitialStateLoaded(_)
                        | Message::CloseRequested
                        | Message::FrameTick
                        | Message::RefreshToday
                        | Message::TodayTimer
                        | Message::CalendarNowTick
                        | Message::ImeInput(_)
                        | Message::TrayOpen
                        | Message::TrayQuit
                        | Message::TrayQuickCapture
                        | Message::GlobalQuickCapture
                        | Message::WindowCloseRequested(_)
                        | Message::WindowClosed(_)
                        | Message::QuickCaptureWindowOpened(_)
                        | Message::QuickCaptureFocusChanged { .. }
                );
        }
        if self.recovery.is_some() || self.close_flush_failed.is_some() {
            return super::window_chrome::gate_allowed(message)
                || matches!(
                    message,
                    Message::SystemTheme(_)
                        | Message::WindowResized(_)
                        | Message::FrameTick
                        | Message::PersistFinished(_, _)
                        | Message::InitialStateLoaded(_)
                        | Message::CloseRequested
                        | Message::Escape
                        | Message::EscapeKey { .. }
                        | Message::ImeInput(_)
                        | Message::PointerDragCancelled
                        | Message::RetrySaveNow
                        | Message::RetryCloseSave
                        | Message::CancelCloseSave
                        | Message::DiscardAndExit
                        | Message::RefreshToday
                        | Message::TodayTimer
                        | Message::CalendarNowTick
                        | Message::RecoveryRetryLoad
                        | Message::RecoveryRestoreBackup
                        | Message::RecoveryRequestFreshStart
                        | Message::RecoveryCancelFreshStart
                        | Message::RecoveryConfirmFreshStart
                        | Message::RecoveryExportRaw
                        | Message::RecoveryBackupRestored(_)
                        | Message::RecoveryFreshStarted(_)
                        | Message::RecoveryRawExported(_)
                        | Message::TrayOpen
                        | Message::TrayQuit
                        | Message::TrayQuickCapture
                        | Message::GlobalQuickCapture
                        | Message::WindowCloseRequested(_)
                        | Message::WindowClosed(_)
                        | Message::QuickCaptureInputChanged(_)
                        | Message::QuickCaptureSubmit
                        | Message::QuickCaptureClose
                        | Message::QuickCaptureWindowOpened(_)
                        | Message::QuickCaptureFocusChanged { .. }
                        | Message::WindowEscape { .. }
                );
        }
        true
    }
}
