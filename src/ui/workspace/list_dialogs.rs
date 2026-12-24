//! Workspace list creation/edit dialog and delete confirmation alert.

use iced::alignment::Vertical;
use iced::font::Weight;
use iced::widget::{Column, Id, Row, button as iced_button, column, container, row, text};
use iced::{Background, Border, Element, Length};

use crate::app::{LIST_NAME_INPUT_ID, ListDialogMode, Message, RelayApp};
use crate::logic::sidebar as sidebar_data;
use crate::logic::workspace_data::ListIconKey;
use crate::strings::messages;
use crate::theme::{self, Palette};
use crate::ui::controls::{ButtonSize, ButtonVariant, button, text_input_with_id};
use crate::ui::icons::icon;
use crate::ui::overlay::{AlertDialogProps, DialogProps, alert_dialog_layer, dialog_layer};

const LIST_DIALOG_WIDTH: f32 = 380.0;
const ICON_OPTION_SIZE: f32 = 36.0;
const ICON_OPTION_RADIUS: f32 = 9.0;

pub(super) fn list_form_dialog_layer<'a>(
    app: &'a RelayApp,
    p: &Palette,
) -> Option<Element<'a, Message>> {
    let dialog = app.list_dialog()?;
    let m = messages(app.settings.locale);
    let palette = *p;
    let title = match dialog.mode {
        ListDialogMode::Create => m.dialogs.create_list_title,
        ListDialogMode::Edit => m.dialogs.edit_list_title,
    };
    let mut props = DialogProps::new(title, Message::CloseListDialog);
    props.description = Some(m.dialogs.list_desc);
    props.show_close = false;
    props.width = LIST_DIALOG_WIDTH;
    props.viewport_height = Some(app.window_height());
    let motion = app.list_dialog_motion();
    props.motion = motion.progress;
    props.inert = motion.closing;

    let name_label = row![
        text(m.dialogs.list_name_label)
            .size(11.5)
            .font(theme::font(Weight::Medium))
            .color(palette.ink.c800),
        text("*")
            .size(11.5)
            .font(theme::font(Weight::Medium))
            .color(palette.ink.c950),
    ]
    .spacing(3.0)
    .align_y(Vertical::Center);
    let input = text_input_with_id(
        m.dialogs.list_name_placeholder,
        dialog.name(),
        Message::ListNameChanged,
        Id::new(LIST_NAME_INPUT_ID),
        &palette,
    );
    let mut name_field = column![name_label, input].spacing(6.0).width(Length::Fill);
    if let Some(error) = dialog.error() {
        name_field = name_field.push(
            text(error)
                .size(11.0)
                .font(theme::font(Weight::Normal))
                .color(palette.ink.c950),
        );
    }

    let icon_label = text(m.dialogs.icon_label)
        .size(11.5)
        .font(theme::font(Weight::Medium))
        .color(palette.ink.c800);
    let grid_rows: Vec<Element<'a, Message>> = sidebar_data::LIST_ICON_OPTIONS
        .chunks(5)
        .map(|chunk| {
            let cells: Vec<Element<'a, Message>> = chunk
                .iter()
                .map(|&key| icon_option(key, dialog.icon() == key, &palette))
                .collect();
            Row::with_children(cells)
                .spacing(6.0)
                .width(Length::Fill)
                .into()
        })
        .collect();
    let grid = Column::with_children(grid_rows)
        .spacing(6.0)
        .width(Length::Fill);
    let icon_field = column![icon_label, grid].spacing(6.0).width(Length::Fill);

    props.body = Some(
        column![name_field, icon_field]
            .spacing(16.0)
            .width(Length::Fill)
            .into(),
    );

    let cancel = button(
        m.common.cancel,
        ButtonVariant::Outline,
        ButtonSize::Default,
        Some(Message::CloseListDialog),
        &palette,
    );
    let submit_label = match dialog.mode {
        ListDialogMode::Create => m.dialogs.create_list_submit,
        ListDialogMode::Edit => m.dialogs.save_submit,
    };
    let can_submit = !dialog.name().trim().is_empty();
    let submit = button(
        submit_label,
        ButtonVariant::Default,
        ButtonSize::Default,
        can_submit.then_some(Message::SubmitListDialog),
        &palette,
    );
    props.footer = Some(row![cancel, submit].spacing(8.0).into());

    Some(dialog_layer(props, &palette))
}

fn icon_option<'a>(key: ListIconKey, selected: bool, p: &Palette) -> Element<'a, Message> {
    let palette = *p;
    let glyph_color = if selected {
        palette.background
    } else {
        palette.ink.c700
    };
    let content = container(icon(key.icon(), 16.0, glyph_color)).center(Length::Fill);
    iced_button(content)
        .width(Length::Fill)
        .height(Length::Fixed(ICON_OPTION_SIZE))
        .padding(0)
        .on_press(Message::ListIconPicked(key))
        .style(move |_, status| {
            let hovered = matches!(
                status,
                iced::widget::button::Status::Hovered | iced::widget::button::Status::Pressed
            );
            let (background, border_color) = if selected {
                (palette.ink.c950, palette.ink.c950)
            } else if hovered {
                (palette.ink.c50, palette.ink.c300)
            } else {
                (palette.background, palette.ink.c200)
            };
            iced::widget::button::Style {
                background: Some(Background::Color(background)),
                text_color: glyph_color,
                border: Border::default()
                    .color(border_color)
                    .width(1.0)
                    .rounded(ICON_OPTION_RADIUS),
                shadow: iced::Shadow::default(),
                snap: true,
            }
        })
        .into()
}

pub(super) fn delete_list_dialog_layer<'a>(
    app: &'a RelayApp,
    p: &Palette,
) -> Option<Element<'a, Message>> {
    let target_id = app.pending_delete_list()?;
    if app.data.lists.len() <= 1 {
        return None;
    }
    let list = app.data.lists.iter().find(|list| list.id == target_id)?;
    let count = sidebar_data::list_task_count(&app.data, target_id);
    let m = messages(app.settings.locale);
    let description = if count > 0 {
        (m.workspace.delete_list_with_tasks)(&list.name, count)
    } else {
        (m.workspace.delete_list_desc)(&list.name)
    };
    let mut props = AlertDialogProps::new(
        m.workspace.delete_list_title,
        m.common.delete,
        m.common.cancel,
        Message::ConfirmDeleteList,
        Message::CancelDeleteList,
    );
    props.description = Some(description);
    props.confirm_variant = ButtonVariant::Destructive;
    let motion = app.delete_list_dialog_motion();
    props.motion = motion.progress;
    props.inert = motion.closing;
    Some(alert_dialog_layer(props, p))
}
