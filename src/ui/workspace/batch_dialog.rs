//! Confirmation alert for deleting the current batch selection.

use iced::Element;

use crate::app::{Message, RelayApp};
use crate::strings::messages;
use crate::theme::Palette;
use crate::ui::controls::ButtonVariant;
use crate::ui::overlay::{AlertDialogProps, alert_dialog_layer};

pub(super) fn batch_delete_dialog_layer<'a>(
    app: &'a RelayApp,
    p: &Palette,
) -> Option<Element<'a, Message>> {
    if !app.pending_batch_delete() {
        return None;
    }
    let count = app.batch_selected_count();
    let m = messages(app.settings.locale);
    let mut props = AlertDialogProps::new(
        m.batch.delete_title,
        m.batch.delete,
        m.common.cancel,
        Message::BatchConfirmDelete,
        Message::BatchCancelDelete,
    );
    props.description = Some((m.batch.delete_desc)(count));
    props.confirm_variant = ButtonVariant::Destructive;
    let motion = app.batch_delete_dialog_motion();
    props.motion = motion.progress;
    props.inert = motion.closing;
    Some(alert_dialog_layer(props, p))
}
