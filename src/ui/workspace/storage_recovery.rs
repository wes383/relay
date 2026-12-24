//! Full-screen boot loading and load-failure recovery screens.

use iced::font::Weight;
use iced::widget::{column, container, opaque, row, text};
use iced::{Background, Border, Element, Length};

use crate::app::{Message, RecoveryState, RelayApp};
use crate::storage::{LoadFailureKind, STORAGE_VERSION};
use crate::strings::{Messages, messages};
use crate::theme::{self, Palette};
use crate::ui::controls::{ButtonSize, ButtonVariant, button};
use crate::ui::icons::{Icon, icon};

const RECOVERY_CARD_WIDTH: f32 = 480.0;

pub fn boot_gate_layer<'a>(app: &'a RelayApp, p: &Palette) -> Option<Element<'a, Message>> {
    let palette = *p;
    if !app.is_bootstrapped() {
        return Some(full_screen_center(loading_card(app, p), palette));
    }
    app.recovery()
        .map(|recovery| full_screen_center(recovery_card(app, recovery, p), palette))
}

fn loading_card<'a>(app: &'a RelayApp, p: &Palette) -> Element<'a, Message> {
    let m = messages(app.settings.locale);
    container(
        column![
            icon(Icon::ListTodo, theme::ICON_LG, p.muted_foreground),
            text(m.storage.loading)
                .size(theme::FONT_SM)
                .font(theme::font(Weight::Medium))
                .color(p.card_foreground),
        ]
        .spacing(theme::SPACE_3)
        .align_x(iced::alignment::Horizontal::Center),
    )
    .padding(theme::SPACE_6)
    .style(card_style(*p))
    .into()
}

fn recovery_card<'a>(
    app: &'a RelayApp,
    recovery: &'a RecoveryState,
    p: &Palette,
) -> Element<'a, Message> {
    let m = messages(app.settings.locale);
    let s = &m.storage;
    let (title, description) = match &recovery.failure.kind {
        LoadFailureKind::ReadFailed => (s.read_failed_title, s.read_failed_desc.to_owned()),
        LoadFailureKind::CorruptFile => (s.corrupt_title, s.corrupt_desc.to_owned()),
        LoadFailureKind::UnsupportedVersion(found) => (
            s.unsupported_title,
            (s.unsupported_desc)(*found, STORAGE_VERSION),
        ),
    };

    let mut sections = column![
        row![
            icon(Icon::Layers, theme::ICON_LG, p.destructive),
            text(title)
                .size(theme::FONT_XL)
                .font(theme::font(Weight::Semibold))
                .color(p.card_foreground)
        ]
        .spacing(theme::SPACE_2)
        .align_y(iced::alignment::Vertical::Center),
        text(description)
            .size(theme::FONT_SM)
            .color(p.muted_foreground)
            .width(Length::Fill),
        detail_box(&recovery.failure.detail, p),
        text(s.original_untouched_note)
            .size(theme::FONT_XS)
            .color(p.muted_foreground),
    ]
    .spacing(theme::SPACE_3)
    .width(Length::Fill);

    let on_press = |message: Message| {
        if recovery.busy { None } else { Some(message) }
    };
    let mut action_buttons = column![
        full_width_button(
            s.retry,
            ButtonVariant::Outline,
            on_press(Message::RecoveryRetryLoad),
            p,
        ),
        full_width_button(
            s.export_raw,
            ButtonVariant::Outline,
            on_press(Message::RecoveryExportRaw),
            p,
        ),
        full_width_button(
            s.start_fresh,
            ButtonVariant::Outline,
            on_press(Message::RecoveryRequestFreshStart),
            p,
        ),
    ]
    .spacing(theme::SPACE_2)
    .width(Length::Fill);

    if recovery.backup_state.is_some() {
        sections = sections.push(
            text(s.backup_available_note)
                .size(theme::FONT_XS)
                .color(p.card_foreground)
                .width(Length::Fill),
        );
        action_buttons = column![full_width_button(
            s.restore_backup,
            ButtonVariant::Default,
            on_press(Message::RecoveryRestoreBackup),
            p,
        )]
        .spacing(theme::SPACE_2)
        .width(Length::Fill)
        .push(action_buttons);
    }
    sections = sections.push(action_buttons);

    if recovery.busy {
        sections = sections.push(
            text(s.loading)
                .size(theme::FONT_XS)
                .color(p.muted_foreground),
        );
    }
    if recovery.confirm_fresh {
        sections = sections.push(confirm_fresh_box(recovery.busy, m, p));
    }
    if let Some(notice) = &recovery.notice {
        sections = sections.push(
            text(notice.clone())
                .size(theme::FONT_XS)
                .color(p.card_foreground)
                .width(Length::Fill),
        );
    }
    if let Some(error) = &recovery.action_error {
        sections = sections.push(
            text((s.action_failed)(error))
                .size(theme::FONT_XS)
                .color(p.destructive)
                .width(Length::Fill),
        );
    }

    container(sections)
        .width(Length::Fill)
        .max_width(RECOVERY_CARD_WIDTH)
        .padding(theme::SPACE_5)
        .style(card_style(*p))
        .into()
}

fn confirm_fresh_box<'a>(busy: bool, m: &'static Messages, p: &Palette) -> Element<'a, Message> {
    let s = &m.storage;
    let on_press = |message: Message| if busy { None } else { Some(message) };
    let buttons = column![
        container(button(
            s.close_cancel,
            ButtonVariant::Outline,
            ButtonSize::Sm,
            on_press(Message::RecoveryCancelFreshStart),
            p,
        ))
        .width(Length::Fill)
        .align_x(iced::alignment::Horizontal::Center),
        container(button(
            s.confirm_fresh_action,
            ButtonVariant::Destructive,
            ButtonSize::Sm,
            on_press(Message::RecoveryConfirmFreshStart),
            p,
        ))
        .width(Length::Fill)
        .align_x(iced::alignment::Horizontal::Center),
    ]
    .spacing(theme::SPACE_2);

    let muted = p.muted;
    container(
        column![
            text(s.confirm_fresh_title)
                .size(theme::FONT_SM)
                .font(theme::font(Weight::Semibold))
                .color(p.card_foreground)
                .width(Length::Fill),
            text(s.confirm_fresh_desc)
                .size(theme::FONT_XS)
                .color(p.muted_foreground)
                .width(Length::Fill),
            buttons,
        ]
        .spacing(theme::SPACE_2),
    )
    .padding(theme::SPACE_3)
    .width(Length::Fill)
    .style(move |_| container::Style {
        background: Some(Background::Color(muted)),
        border: Border::default().rounded(theme::RADIUS_MD),
        ..Default::default()
    })
    .into()
}

fn detail_box<'a>(detail: &str, p: &Palette) -> Element<'a, Message> {
    let detail = detail.to_owned();
    let muted = p.muted;
    container(
        text(detail)
            .size(theme::FONT_XS)
            .color(p.muted_foreground)
            .width(Length::Fill),
    )
    .padding(theme::SPACE_2)
    .width(Length::Fill)
    .style(move |_| container::Style {
        background: Some(Background::Color(muted)),
        border: Border::default().rounded(theme::RADIUS_MD),
        ..Default::default()
    })
    .into()
}

fn full_width_button<'a>(
    label: &'static str,
    variant: ButtonVariant,
    on_press: Option<Message>,
    p: &Palette,
) -> Element<'a, Message> {
    container(button(label, variant, ButtonSize::Sm, on_press, p))
        .width(Length::Fill)
        .align_x(iced::alignment::Horizontal::Center)
        .into()
}

fn full_screen_center<'a>(content: Element<'a, Message>, p: Palette) -> Element<'a, Message> {
    opaque(
        container(iced::widget::center(content))
            .width(Length::Fill)
            .height(Length::Fill)
            .padding(theme::SPACE_4)
            .style(move |_| container::Style {
                background: Some(Background::Color(p.canvas)),
                ..Default::default()
            }),
    )
}

fn card_style(p: Palette) -> impl Fn(&iced::Theme) -> container::Style {
    move |_| container::Style {
        background: Some(Background::Color(p.card)),
        border: Border::default()
            .color(p.border)
            .width(1.0)
            .rounded(theme::RADIUS_XL),
        ..Default::default()
    }
}
