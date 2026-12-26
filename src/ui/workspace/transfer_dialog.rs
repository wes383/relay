//! Import confirmation dialog: merge into current data or replace everything.

use iced::alignment::Vertical;
use iced::font::Weight;
use iced::widget::{column, row, text};
use iced::{Element, Length};

use crate::app::{Message, RelayApp};
use crate::strings::messages;
use crate::theme::{self, Palette};
use crate::ui::controls::{ButtonSize, ButtonVariant, button};
use crate::ui::overlay::{AlertDialogProps, alert_dialog_layer};

pub(super) fn import_dialog_layer<'a>(
    app: &'a RelayApp,
    p: &Palette,
) -> Option<Element<'a, Message>> {
    let state = app.pending_import()?;
    let m = messages(app.settings.locale);
    let lists = state.data.lists.len();
    let tasks = state.data.tasks.len();
    let mut props = AlertDialogProps::new(
        m.transfer.import_title,
        m.transfer.merge,
        m.common.cancel,
        Message::ImportConfirmMerge,
        Message::ImportCancel,
    );
    props.description = Some((m.transfer.import_desc)(lists, tasks));
    let hint_style = |value: &'static str| -> Element<'a, Message> {
        text(value)
            .size(12.0)
            .font(theme::font(Weight::Normal))
            .color(p.ink.c700)
            .into()
    };
    let replace_button = button(
        m.transfer.replace,
        ButtonVariant::Destructive,
        ButtonSize::Sm,
        Some(Message::ImportConfirmReplace),
        p,
    );
    let body: Element<'a, Message> = column![
        hint_style(m.transfer.merge_hint),
        row![replace_button]
            .align_y(Vertical::Center)
            .width(Length::Fill),
        hint_style(m.transfer.replace_hint),
    ]
    .spacing(8.0)
    .width(Length::Fill)
    .into();
    props.body = Some(body);
    let motion = app.import_dialog_motion();
    props.motion = motion.progress;
    props.inert = motion.closing;
    Some(alert_dialog_layer(props, p))
}
