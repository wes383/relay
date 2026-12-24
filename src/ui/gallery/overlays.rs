//! Modal layers and popover body used by the Gallery.

use iced::font::Weight;
use iced::widget::{Id, column, row, text};
use iced::{Element, Length};

use super::Message;
use super::state::{DIALOG_INPUT_ID, Gallery, ModalKind};
use crate::strings::{GalleryMessages, Messages, gallery, messages};
use crate::theme::{self, FONT_SM, FONT_XS, Palette};
use crate::ui::controls::{ButtonSize, ButtonVariant, button, text_input_with_id};
use crate::ui::overlay::{
    AlertDialogProps, DialogProps, SheetProps, SheetSide, alert_dialog_layer, dialog_layer,
    sheet_layer,
};

pub(super) fn modal_layer<'a>(
    app: &'a Gallery,
    kind: ModalKind,
    p: &Palette,
) -> Element<'a, Message> {
    let g = gallery(app.locale);
    let m = messages(app.locale);
    match kind {
        ModalKind::Dialog => dialog_layer(dialog_props(app, g, m, p), p),
        ModalKind::LongDialog => dialog_layer(long_dialog_props(g, p), p),
        ModalKind::Alert => alert_dialog_layer(alert_props(g, m), p),
        ModalKind::Sheet => sheet_layer(sheet_props(g, m, p), p),
    }
}

pub(super) fn popover_content<'a>(g: &'a GalleryMessages, p: &Palette) -> Element<'a, Message> {
    column![
        text(g.popover_title)
            .size(13.5)
            .font(theme::font(Weight::Medium))
            .color(p.popover_foreground),
        text(g.popover_body)
            .size(12.0)
            .font(theme::font(Weight::Normal))
            .color(p.muted_foreground),
    ]
    .spacing(6)
    .width(Length::Fill)
    .into()
}

fn dialog_props<'a>(
    app: &'a Gallery,
    g: &'a GalleryMessages,
    m: &'a Messages,
    p: &Palette,
) -> DialogProps<'a, Message> {
    let mut props = DialogProps::new(m.dialogs.edit_title, Message::CloseDialog);
    props.description = Some(m.dialogs.edit_desc);

    let label = text(m.dialogs.title_label)
        .size(FONT_XS)
        .font(theme::font(Weight::Medium))
        .color(p.muted_foreground);
    let input = text_input_with_id(
        m.dialogs.title_placeholder,
        &app.dialog_input,
        Message::DialogInputChanged,
        Id::new(DIALOG_INPUT_ID),
        p,
    );
    let note = text(g.dialog_note)
        .size(11.5)
        .font(theme::font(Weight::Normal))
        .color(p.muted_foreground);
    props.body = Some(column![label, input, note].spacing(6).into());

    let cancel = button(
        m.common.cancel,
        ButtonVariant::Outline,
        ButtonSize::Default,
        Some(Message::CloseDialog),
        p,
    );
    let save = button(
        m.dialogs.save_submit,
        ButtonVariant::Default,
        ButtonSize::Default,
        Some(Message::SaveDialog),
        p,
    );
    props.footer = Some(row![cancel, save].spacing(8).into());
    props
}

fn long_dialog_props<'a>(g: &'a GalleryMessages, p: &Palette) -> DialogProps<'a, Message> {
    let mut props = DialogProps::new(g.long_dialog_title, Message::CloseDialog);
    props.description = Some(g.long_dialog_desc);
    let paragraphs: Vec<Element<'a, Message>> = g
        .long_dialog_paragraphs
        .iter()
        .map(|paragraph| {
            text(*paragraph)
                .size(FONT_SM)
                .font(theme::font(Weight::Normal))
                .color(p.foreground)
                .into()
        })
        .collect();
    props.body = Some(column(paragraphs).spacing(12).into());
    props.footer = Some(button(
        g.long_dialog_close,
        ButtonVariant::Default,
        ButtonSize::Default,
        Some(Message::CloseDialog),
        p,
    ));
    props
}

fn alert_props<'a>(g: &'a GalleryMessages, m: &'a Messages) -> AlertDialogProps<'a, Message> {
    let mut props = AlertDialogProps::new(
        m.workspace.delete_task_title,
        m.common.delete,
        m.common.cancel,
        Message::ConfirmAlert,
        Message::CancelAlert,
    );
    props.description = Some((m.workspace.delete_task_desc)(g.demo_task_title));
    props.confirm_variant = ButtonVariant::Destructive;
    props
}

fn sheet_props<'a>(
    g: &'a GalleryMessages,
    m: &'a Messages,
    p: &Palette,
) -> SheetProps<'a, Message> {
    let mut props = SheetProps::new(g.sheet_title, SheetSide::Right, Message::CloseSheet);
    props.description = Some(g.sheet_desc);
    props.body = Some(
        text(g.sheet_body)
            .size(FONT_SM)
            .font(theme::font(Weight::Normal))
            .color(p.foreground)
            .into(),
    );
    let cancel = button(
        m.common.cancel,
        ButtonVariant::Outline,
        ButtonSize::Default,
        Some(Message::CloseSheet),
        p,
    );
    let save = button(
        m.common.save,
        ButtonVariant::Default,
        ButtonSize::Default,
        Some(Message::CloseSheet),
        p,
    );
    props.footer = Some(row![cancel, save].spacing(8).into());
    props
}
