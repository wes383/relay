//! State for the design-system Gallery application.

use std::time::{Duration, Instant};

use iced::theme::Mode;
use iced::widget::{Id, text_editor};

use super::Message;
use crate::logic::i18n::Locale;
use crate::strings::gallery;
use crate::theme::ThemePreference;
use crate::ui::overlay::{FocusReturn, SelectOption, TOAST_DURATION_MS, ToastEntry};

pub const SEARCH_INPUT_ID: &str = "gallery-search-input";
pub const DIALOG_INPUT_ID: &str = "gallery-dialog-input";

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ModalKind {
    Dialog,
    LongDialog,
    Alert,
    Sheet,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum MenuAction {
    Edit,
    Complete,
    Delete,
}

pub struct Gallery {
    pub(crate) locale: Locale,
    pub(crate) theme_pref: ThemePreference,
    pub(crate) system_mode: Mode,
    pub(crate) title_input: String,
    pub(crate) search_input: String,
    pub(crate) editor: text_editor::Content,
    pub(crate) checked: bool,
    pub(crate) select_options: Vec<SelectOption<'static, usize>>,
    pub(crate) modal: Option<ModalKind>,
    pub(crate) popover_open: bool,
    pub(crate) dropdown_open: bool,
    pub(crate) long_dropdown_open: bool,
    pub(crate) select_open: bool,
    pub(crate) select_filter: Option<usize>,
    pub(crate) dialog_input: String,
    pub(crate) toasts: Vec<ToastEntry<Message>>,
    pub(crate) toast_deadlines: Vec<(u64, Instant)>,
    next_toast_id: u64,
    pub(crate) return_focus: FocusReturn,
}

pub fn initial_locale() -> Locale {
    if sys_locale::get_locale().is_some_and(|locale| locale.to_ascii_lowercase().starts_with("zh"))
    {
        Locale::Zh
    } else {
        Locale::En
    }
}

fn select_options(locale: Locale) -> Vec<SelectOption<'static, usize>> {
    gallery(locale)
        .select_options
        .into_iter()
        .enumerate()
        .map(|(index, label)| SelectOption {
            value: index,
            label,
            icon: None,
        })
        .collect()
}

impl Gallery {
    pub fn new(locale: Locale) -> Self {
        Self {
            locale,
            theme_pref: ThemePreference::System,
            system_mode: Mode::Light,
            title_input: String::new(),
            search_input: String::new(),
            editor: text_editor::Content::new(),
            checked: false,
            select_options: select_options(locale),
            modal: None,
            popover_open: false,
            dropdown_open: false,
            long_dropdown_open: false,
            select_open: false,
            select_filter: None,
            dialog_input: String::new(),
            toasts: Vec::new(),
            toast_deadlines: Vec::new(),
            next_toast_id: 0,
            return_focus: FocusReturn::default(),
        }
    }

    pub(crate) fn rebuild_for_locale(&mut self) {
        self.select_options = select_options(self.locale);
    }

    pub(crate) fn close_floating(&mut self) {
        self.popover_open = false;
        self.dropdown_open = false;
        self.long_dropdown_open = false;
        self.select_open = false;
    }

    pub(crate) fn open_modal(&mut self, kind: ModalKind) {
        self.close_floating();
        self.modal = Some(kind);
        self.return_focus = FocusReturn::from_id(Id::new(SEARCH_INPUT_ID));
    }

    pub(crate) fn allocate_toast_id(&mut self) -> u64 {
        self.next_toast_id += 1;
        self.next_toast_id
    }

    pub(crate) fn add_toast(&mut self, entry: ToastEntry<Message>) {
        let deadline = Instant::now() + Duration::from_millis(TOAST_DURATION_MS);
        self.toast_deadlines.push((entry.id, deadline));
        self.toasts.push(entry);
    }

    pub(crate) fn remove_toast(&mut self, id: u64) {
        self.toasts.retain(|toast| toast.id != id);
        self.toast_deadlines.retain(|(toast_id, _)| *toast_id != id);
    }

    pub(crate) fn prune_toasts(&mut self) {
        let now = Instant::now();
        let expired: Vec<u64> = self
            .toast_deadlines
            .iter()
            .filter(|(_, deadline)| *deadline <= now)
            .map(|(id, _)| *id)
            .collect();
        for id in expired {
            self.remove_toast(id);
        }
    }
}
