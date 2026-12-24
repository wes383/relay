//! Gallery update logic: controlled component state and overlay lifecycle.

use iced::Task;
use iced::widget::{Id, operation};

use super::Message;
use super::state::{DIALOG_INPUT_ID, Gallery, MenuAction, ModalKind};
use crate::strings::{gallery, messages};
use crate::ui::overlay::ToastEntry;

fn focus_id(id: &'static str) -> Task<Message> {
    operation::focus(Id::new(id))
}

fn close_modal(app: &mut Gallery) -> Task<Message> {
    if app.modal.take().is_some() {
        app.dialog_input.clear();
        app.return_focus.restore()
    } else {
        Task::none()
    }
}

fn push_completed_toast(app: &mut Gallery) {
    let m = messages(app.locale);
    let g = gallery(app.locale);
    let id = app.allocate_toast_id();
    let entry = ToastEntry::new(id, m.toast.completed.to_owned(), Message::ToastDismiss(id))
        .description(g.demo_task_title.to_owned())
        .action(m.toast.undo.to_owned(), Message::ToastUndo(id));
    app.add_toast(entry);
}

pub(super) fn update(app: &mut Gallery, message: Message) -> Task<Message> {
    match message {
        Message::SystemTheme(mode) => app.system_mode = mode,
        Message::ThemeSelected(preference) => app.theme_pref = preference,
        Message::LocaleSelected(locale) => {
            if app.locale != locale {
                app.locale = locale;
                app.rebuild_for_locale();
            }
        }
        Message::TitleChanged(value) => app.title_input = value,
        Message::SearchChanged(value) => app.search_input = value,
        Message::EditorAction(action) => app.editor.perform(action),
        Message::CheckboxToggled(checked) => app.checked = checked,
        Message::OpenDialog => {
            app.open_modal(ModalKind::Dialog);
            app.dialog_input.clear();
            return focus_id(DIALOG_INPUT_ID);
        }
        Message::OpenLongDialog => app.open_modal(ModalKind::LongDialog),
        Message::CloseDialog | Message::SaveDialog => return close_modal(app),
        Message::DialogInputChanged(value) => app.dialog_input = value,
        Message::OpenAlert => app.open_modal(ModalKind::Alert),
        Message::CancelAlert => return close_modal(app),
        Message::ConfirmAlert => {
            let task = close_modal(app);
            let m = messages(app.locale);
            let g = gallery(app.locale);
            let id = app.allocate_toast_id();
            app.add_toast(
                ToastEntry::new(
                    id,
                    m.common.delete_task.to_owned(),
                    Message::ToastDismiss(id),
                )
                .description(g.alert_deleted_desc.to_owned()),
            );
            return task;
        }
        Message::OpenSheet => app.open_modal(ModalKind::Sheet),
        Message::CloseSheet => return close_modal(app),
        Message::OpenPopover => {
            app.close_floating();
            app.popover_open = true;
        }
        Message::ClosePopover => app.popover_open = false,
        Message::OpenDropdown => {
            app.close_floating();
            app.dropdown_open = true;
        }
        Message::CloseDropdown => app.dropdown_open = false,
        Message::OpenLongDropdown => {
            app.close_floating();
            app.long_dropdown_open = true;
        }
        Message::CloseLongDropdown => app.long_dropdown_open = false,
        Message::OpenSelect => {
            app.close_floating();
            app.select_open = true;
        }
        Message::CloseSelect => app.select_open = false,
        Message::SelectFilter(index) => {
            app.select_filter = Some(index);
            app.select_open = false;
        }
        Message::MenuAction(action) => {
            app.dropdown_open = false;
            match action {
                MenuAction::Edit => {
                    app.open_modal(ModalKind::Dialog);
                    app.dialog_input.clear();
                    return focus_id(DIALOG_INPUT_ID);
                }
                MenuAction::Complete => push_completed_toast(app),
                MenuAction::Delete => app.open_modal(ModalKind::Alert),
            }
        }
        Message::ShowToast => push_completed_toast(app),
        Message::ToastUndo(id) => app.remove_toast(id),
        Message::ToastDismiss(id) | Message::ToastExpire(id) => app.remove_toast(id),
        Message::ToastTick => app.prune_toasts(),
        Message::Escape => {
            if app.modal.is_some() {
                return close_modal(app);
            }
            if app.select_open {
                app.select_open = false;
            } else if app.long_dropdown_open {
                app.long_dropdown_open = false;
            } else if app.dropdown_open {
                app.dropdown_open = false;
            } else if app.popover_open {
                app.popover_open = false;
            }
        }
        Message::Nothing => {}
    }
    Task::none()
}
