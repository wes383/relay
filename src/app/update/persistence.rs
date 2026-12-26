use crate::app::{Message, RelayApp};
use iced::Task;

pub(super) fn handles(message: &Message) -> bool {
    matches!(
        message,
        Message::InitialStateLoaded(..)
            | Message::PersistFinished(..)
            | Message::RetrySaveNow
            | Message::RetryCloseSave
            | Message::CancelCloseSave
            | Message::DiscardAndExit
            | Message::RecoveryRetryLoad
            | Message::RecoveryRestoreBackup
            | Message::RecoveryRequestFreshStart
            | Message::RecoveryCancelFreshStart
            | Message::RecoveryConfirmFreshStart
            | Message::RecoveryExportRaw
            | Message::RecoveryRawExported(..)
            | Message::CloseRequested
    )
}

impl RelayApp {
    pub(super) fn persistence_message(&mut self, message: Message) -> Task<Message> {
        match message {
            Message::InitialStateLoaded(outcome) => {
                self.handle_initial_state_loaded(*outcome);
                Task::none()
            }
            Message::PersistFinished(seq, result) => self.handle_persist_finished(seq, result),
            Message::RetrySaveNow => self.retry_save_now(),
            Message::RetryCloseSave => self.retry_close_save(),
            Message::CancelCloseSave => {
                self.cancel_close_save();
                Task::none()
            }
            Message::DiscardAndExit => self.discard_and_exit(),
            Message::RecoveryRetryLoad => self.recovery_retry_load(),
            Message::RecoveryRestoreBackup => self.recovery_restore_backup(),
            Message::RecoveryRequestFreshStart => {
                self.recovery_request_fresh();
                Task::none()
            }
            Message::RecoveryCancelFreshStart => {
                self.recovery_cancel_fresh();
                Task::none()
            }
            Message::RecoveryConfirmFreshStart => self.recovery_confirm_fresh(),
            Message::RecoveryExportRaw => self.recovery_export_raw(),
            Message::RecoveryRawExported(result) => {
                self.handle_recovery_raw_exported(result);
                Task::none()
            }
            Message::CloseRequested => self.handle_close_requested(),
            _ => unreachable!("message routed to matching variant group"),
        }
    }
}
