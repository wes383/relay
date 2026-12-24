//! Design-system Gallery application: state, messages, theme, and subscriptions.

mod controls;
mod overlays;
mod state;
mod triggers;
mod update;
mod view;

pub use state::{Gallery, MenuAction, ModalKind};

use iced::theme::Mode;
use iced::widget::text_editor;
use iced::{Element, Event, Size, Subscription, Task, event, system, window};

use crate::logic::i18n::Locale;
use crate::theme::{ResolvedTheme, ThemePreference, resolve_theme, theme};
use crate::ui::overlay::is_escape;

#[derive(Debug, Clone)]
pub enum Message {
    SystemTheme(Mode),
    ThemeSelected(ThemePreference),
    LocaleSelected(Locale),
    TitleChanged(String),
    SearchChanged(String),
    EditorAction(text_editor::Action),
    CheckboxToggled(bool),
    OpenDialog,
    OpenLongDialog,
    CloseDialog,
    SaveDialog,
    DialogInputChanged(String),
    OpenAlert,
    CancelAlert,
    ConfirmAlert,
    OpenSheet,
    CloseSheet,
    OpenPopover,
    ClosePopover,
    OpenDropdown,
    CloseDropdown,
    OpenLongDropdown,
    CloseLongDropdown,
    OpenSelect,
    CloseSelect,
    SelectFilter(usize),
    MenuAction(MenuAction),
    ShowToast,
    ToastUndo(u64),
    ToastDismiss(u64),
    ToastExpire(u64),
    ToastTick,
    Escape,
    Nothing,
}

impl Gallery {
    pub fn boot() -> (Self, Task<Message>) {
        let gallery = Self::new(state::initial_locale());
        (gallery, system::theme().map(Message::SystemTheme))
    }

    pub fn window_size() -> Size {
        Size::new(1120.0, 760.0)
    }

    pub fn window_title(&self) -> String {
        crate::strings::gallery(self.locale).title.to_owned()
    }

    pub fn theme(&self) -> iced::Theme {
        theme(self.is_dark())
    }

    pub fn subscription(&self) -> Subscription<Message> {
        let mut subscriptions = vec![
            system::theme_changes().map(Message::SystemTheme),
            event::listen_with(map_event),
        ];
        if !self.toasts.is_empty() {
            subscriptions.push(window::frames().map(|_| Message::ToastTick));
        }
        Subscription::batch(subscriptions)
    }

    pub fn update(&mut self, message: Message) -> Task<Message> {
        update::update(self, message)
    }

    pub fn view(&self) -> Element<'_, Message> {
        view::view(self)
    }

    pub fn is_dark(&self) -> bool {
        resolve_theme(self.theme_pref, matches!(self.system_mode, Mode::Dark))
            == ResolvedTheme::Dark
    }
}

fn map_event(event: Event, _status: event::Status, _window: window::Id) -> Option<Message> {
    is_escape(&event).then_some(Message::Escape)
}
