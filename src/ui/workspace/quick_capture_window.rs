//! Compact always-on-top quick-capture window view (global hotkey / tray).

use iced::alignment::{Horizontal, Vertical};
use iced::font::Weight;
use iced::widget::{column, container, row, space, stack, text, text_input};
use iced::{Background, Border, Element, Length, Padding};

use super::quick_add::{quick_add_input_style, quick_add_preview};
use crate::app::{Message, QuickAddState, RelayApp, quick_capture_input_id};
use crate::strings::{Messages, messages};
use crate::theme::{self, Palette, RADIUS_XL};
use crate::ui::controls::{ButtonSize, ButtonVariant, button, kbd};
use crate::ui::icons::{Icon, icon};

pub(crate) fn quick_capture_window_view<'a>(
    app: &'a RelayApp,
    p: &Palette,
) -> Element<'a, Message> {
    let palette = *p;
    let Some(state) = app.quick_capture_add() else {
        return container(space())
            .width(Length::Fill)
            .height(Length::Fill)
            .into();
    };
    let m = messages(app.settings.locale);
    let input = container(capture_input(state, m, &palette))
        .padding(Padding::from([2, 2]))
        .width(Length::Fill);
    let preview = container(quick_add_preview(state, app, m, &palette))
        .padding(Padding::from([0, 6]))
        .width(Length::Fill)
        .height(Length::Fixed(58.0))
        .clip(true);
    let footer = container(capture_footer(state, m, &palette))
        .padding(Padding {
            top: 2.0,
            right: 2.0,
            bottom: 2.0,
            left: 6.0,
        })
        .width(Length::Fill);
    let panel = container(
        column![
            input,
            preview,
            space().width(Length::Fill).height(Length::Fill),
            footer
        ]
        .spacing(6.0)
        .width(Length::Fill)
        .height(Length::Fill),
    )
    .width(Length::Fill)
    .height(Length::Fill)
    .padding(Padding::from([10, 10]))
    .style(move |_| container::Style {
        text_color: Some(palette.popover_foreground),
        background: Some(Background::Color(palette.popover)),
        border: Border {
            color: theme::alpha(palette.foreground, 0.10),
            width: 1.0,
            radius: RADIUS_XL.into(),
        },
        ..Default::default()
    });
    container(panel)
        .width(Length::Fill)
        .height(Length::Fill)
        .padding(Padding::from(8))
        .style(move |_| container::Style {
            background: Some(Background::Color(palette.canvas)),
            ..Default::default()
        })
        .into()
}

fn capture_input<'a>(
    state: &'a QuickAddState,
    m: &'static Messages,
    p: &Palette,
) -> Element<'a, Message> {
    let palette = *p;
    let field = text_input(m.quick_add.placeholder, &state.input)
        .id(quick_capture_input_id())
        .padding(Padding {
            top: 10.0,
            right: 12.0,
            bottom: 10.0,
            left: 34.0,
        })
        .line_height(1.3)
        .size(14.0)
        .font(theme::font(Weight::Normal))
        .width(Length::Fill)
        .on_input(Message::QuickCaptureInputChanged)
        .on_submit(Message::QuickCaptureSubmit)
        .style(move |_, status| quick_add_input_style(palette, status));
    let glyph = container(icon(
        Icon::Plus,
        16.0,
        theme::alpha(p.muted_foreground, 0.75),
    ))
    .width(Length::Fill)
    .height(Length::Fill)
    .padding(Padding {
        left: 12.0,
        ..Padding::ZERO
    })
    .align_x(Horizontal::Left)
    .align_y(Vertical::Center);
    stack![field, glyph].width(Length::Fill).into()
}

fn capture_footer<'a>(
    state: &'a QuickAddState,
    m: &'static Messages,
    p: &Palette,
) -> Element<'a, Message> {
    let palette = *p;
    let can_submit = !state.parsed.clean_title.trim().is_empty();
    let separator = || {
        text("·")
            .size(11.0)
            .font(theme::font(Weight::Normal))
            .color(palette.muted_foreground)
    };
    let hints = row![
        kbd("Enter", &palette),
        hint(m.quick_add.enter_action, &palette),
        separator(),
        kbd("Esc", &palette),
        hint(m.quick_add.escape_action, &palette),
    ]
    .spacing(6.0)
    .align_y(Vertical::Center);
    let submit = button(
        m.quick_add.submit,
        ButtonVariant::Default,
        ButtonSize::Sm,
        can_submit.then_some(Message::QuickCaptureSubmit),
        &palette,
    );
    row![hints, space().width(Length::Fill), submit,]
        .spacing(10.0)
        .align_y(Vertical::Center)
        .width(Length::Fill)
        .into()
}

fn hint<'a>(label: &'static str, p: &Palette) -> Element<'a, Message> {
    text(label)
        .size(11.0)
        .font(theme::font(Weight::Normal))
        .color(p.muted_foreground)
        .into()
}
