//! Task create/edit dialog and task delete confirmation alert.

use iced::alignment::Vertical;
use iced::font::Weight;
use iced::widget::{column, row, text};
use iced::{Element, Length};

use super::date_picker::{
    DatePickerPanelProps, TASK_DIALOG_DUE_TIME_IDS, TimeInputProps, date_field_trigger,
    date_picker_panel, date_picker_popup, time_input,
};
use super::task_dialog_fields::{field_label, priority_field};
use super::task_dialog_recurrence::recurrence_section;
use super::task_dialog_reminder::reminder_field;
use crate::app::{Message, RelayApp, TaskDialogDropdown, TaskDialogMode, task_dialog_title_id};
use crate::logic::date_key::parse_date_key;
use crate::logic::date_picker::{format_picker_date_label, month_or_today};
use crate::logic::quick_date_options::get_quick_date_options;
use crate::strings::messages;
use crate::theme::{self, Palette};
use crate::ui::controls::{ButtonSize, ButtonVariant, button, text_input_with_id};
use crate::ui::overlay::{
    AlertDialogProps, DialogProps, SelectConfig, SelectEvents, SelectOption, alert_dialog_layer,
    dialog_layer, select,
};

const TASK_DIALOG_WIDTH: f32 = 480.0;
const TASK_DIALOG_FIELD_WIDTH: f32 = 447.0;
const TASK_DIALOG_BODY_MAX_HEIGHT: f32 = 520.0;

pub(super) fn task_form_dialog_layer<'a>(
    app: &'a RelayApp,
    p: &Palette,
) -> Option<Element<'a, Message>> {
    let dialog = app.task_dialog()?;
    let m = messages(app.settings.locale);
    let palette = *p;
    let title = match dialog.mode {
        TaskDialogMode::Create => m.dialogs.create_title,
        TaskDialogMode::Edit => m.dialogs.edit_title,
    };
    let mut props = DialogProps::new(title, Message::TaskDialogCancel);
    props.description = Some(match dialog.mode {
        TaskDialogMode::Create => m.dialogs.create_desc,
        TaskDialogMode::Edit => m.dialogs.edit_desc,
    });
    props.show_close = false;
    props.width = TASK_DIALOG_WIDTH;
    props.body_max_height = TASK_DIALOG_BODY_MAX_HEIGHT;
    props.viewport_height = Some(app.window_height());
    let motion = app.task_dialog_motion();
    props.motion = motion.progress;
    props.inert = motion.closing;

    let title_input = text_input_with_id(
        m.dialogs.title_placeholder,
        &dialog.title,
        Message::TaskDialogTitleChanged,
        task_dialog_title_id(),
        &palette,
    );
    let mut title_field = column![field_label(m.dialogs.title_label, true, p), title_input,]
        .spacing(6.0)
        .width(Length::Fill);
    if let Some(error) = dialog.error {
        title_field = title_field.push(
            text(error)
                .size(11.0)
                .font(theme::font(Weight::Normal))
                .color(palette.ink.c950),
        );
    }

    let description_field = column![
        field_label(m.dialogs.description_label, false, p),
        crate::ui::controls::text_editor_with_id(
            &dialog.description,
            m.dialogs.description_placeholder,
            Message::TaskDialogDescriptionAction,
            crate::app::task_dialog_description_id(),
            &palette,
        ),
    ]
    .spacing(6.0)
    .width(Length::Fill);

    let list_options: Vec<SelectOption<'a, String>> = app
        .data
        .lists
        .iter()
        .map(|list| SelectOption::with_icon(list.id.clone(), list.name.as_str(), list.icon.icon()))
        .collect();
    let list_select = select(
        m.dialogs.list_placeholder,
        list_options,
        Some(&dialog.list_id),
        SelectConfig::new(
            dialog.open_dropdown == Some(TaskDialogDropdown::List),
            SelectEvents {
                on_open: Message::TaskDialogListToggle,
                on_dismiss: Message::TaskDialogDropdownClose,
            },
            Length::Fill,
            TASK_DIALOG_FIELD_WIDTH,
        )
        .highlighted(app.menu_highlight(crate::app::MenuScope::TaskDialogList)),
        Message::TaskDialogListSelected,
        p,
    );
    let list_field = column![field_label(m.dialogs.list_label, false, p), list_select,]
        .spacing(6.0)
        .width(Length::Fill);

    let locale = app.settings.locale;
    let due_open = dialog.open_dropdown == Some(TaskDialogDropdown::DueDate);
    let due_label = format_picker_date_label(
        &dialog.due_date,
        &app.today,
        locale,
        app.settings.date_format,
    );
    let due_trigger = date_field_trigger(
        &due_label,
        m.date_picker.select_date,
        due_open,
        Message::TaskDialogDuePickerToggle,
        p,
    );
    let due_month = month_or_today(&dialog.due_picker_month, &app.today);
    let quick_dates = get_quick_date_options(&app.today, locale, app.settings.week_start);
    let base_palette = *p;
    let build_due_panel = move |popup_p: &Palette| {
        date_picker_panel(
            DatePickerPanelProps {
                date: &dialog.due_date,
                today: &app.today,
                view_month: &due_month,
                min_date: None,
                locale,
                week_start: app.settings.week_start,
                quick_dates: &quick_dates,
                show_clear: true,
                clear_label: m.date_picker.clear_date,
                on_date: Message::TaskDialogDueDateChanged,
                on_quick: None,
                on_clear: Some(Message::TaskDialogDueDateChanged(String::new())),
                on_prev_month: Message::TaskDialogDueMonthShift(-1),
                on_next_month: Message::TaskDialogDueMonthShift(1),
            },
            popup_p,
        )
    };
    let date_field = column![
        field_label(m.date_picker.due_date, false, p),
        date_picker_popup(
            due_trigger,
            build_due_panel,
            due_open,
            Message::TaskDialogDropdownClose,
            &base_palette,
        ),
    ]
    .spacing(6.0)
    .width(Length::Fill);
    let time_enabled = parse_date_key(dialog.due_date.trim()).is_some();
    let time_open = dialog.open_dropdown == Some(TaskDialogDropdown::DueTime);
    let time_field = column![
        field_label(m.date_picker.time, false, p),
        time_input(
            TimeInputProps {
                placeholder: "--:--",
                value: &dialog.due_time,
                enabled: time_enabled,
                compact: false,
                open: time_open,
                locale,
                time_format: app.settings.time_format,
                ids: TASK_DIALOG_DUE_TIME_IDS,
                on_change: Message::TaskDialogDueTimeChanged,
                on_toggle: Message::TaskDialogDueTimePickerToggle,
                on_close: Message::TaskDialogDropdownClose,
            },
            p,
        ),
    ]
    .spacing(6.0)
    .width(Length::Fill);
    let due_row = row![date_field, time_field]
        .spacing(12.0)
        .align_y(Vertical::Top)
        .width(Length::Fill);

    props.body = Some(
        column![
            title_field,
            description_field,
            list_field,
            due_row,
            reminder_field(app, dialog, p),
            recurrence_section(app, dialog, p),
            priority_field(dialog.priority, app.settings.locale, m, p),
        ]
        .spacing(14.0)
        .width(Length::Fill)
        .into(),
    );

    let cancel = button(
        m.common.cancel,
        ButtonVariant::Outline,
        ButtonSize::Default,
        Some(Message::TaskDialogCancel),
        &palette,
    );
    let submit_label = match dialog.mode {
        TaskDialogMode::Create => m.dialogs.create_submit,
        TaskDialogMode::Edit => m.dialogs.save_submit,
    };
    let can_submit = !dialog.title.trim().is_empty();
    let submit = button(
        submit_label,
        ButtonVariant::Default,
        ButtonSize::Default,
        can_submit.then_some(Message::TaskDialogSubmit),
        &palette,
    );
    props.footer = Some(row![cancel, submit].spacing(8.0).into());

    Some(dialog_layer(props, &palette))
}

pub(super) fn delete_task_dialog_layer<'a>(
    app: &'a RelayApp,
    p: &Palette,
) -> Option<Element<'a, Message>> {
    let target_id = app.pending_delete_task()?;
    let task = app.data.tasks.iter().find(|task| task.id == target_id)?;
    let m = messages(app.settings.locale);
    let description = (m.workspace.delete_task_desc)(&task.title);
    let mut props = AlertDialogProps::new(
        m.workspace.delete_task_title,
        m.common.delete,
        m.common.cancel,
        Message::ConfirmDeleteTask,
        Message::CancelDeleteTask,
    );
    props.description = Some(description);
    props.confirm_variant = ButtonVariant::Destructive;
    let motion = app.delete_task_dialog_motion();
    props.motion = motion.progress;
    props.inert = motion.closing;
    Some(alert_dialog_layer(props, p))
}
