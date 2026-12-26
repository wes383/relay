use iced::alignment::{Horizontal, Vertical};
use iced::font::Weight;
use iced::widget::text_input::Status as InputStatus;
use iced::widget::{column, container, opaque, row, stack, text, text_input};
use iced::{Background, Border, Element, Length, Padding, Theme, Vector};

mod preview;

pub(super) use self::preview::quick_add_preview;
use crate::app::{Message, QuickAddState, RelayApp, quick_add_input_id};
use crate::logic::animation::OVERLAY_SLIDE;
use crate::logic::quick_add::quick_add_geometry;
use crate::strings::{Messages, messages};
use crate::theme::{self, Palette, RADIUS_MD, RADIUS_XL};
use crate::ui::controls::{ButtonSize, ButtonVariant, IgnoreInput, Motion, button, kbd};
use crate::ui::icons::{Icon, icon};
use crate::ui::overlay::backdrop_with_opacity;

pub(super) fn quick_add_layer<'a>(app: &'a RelayApp, p: &Palette) -> Option<Element<'a, Message>> {
    let state = app.quick_add()?;
    let motion = app.quick_add_motion();
    let palette = *p;
    let m = messages(app.settings.locale);
    let geometry = quick_add_geometry(app.window_width(), app.window_height());

    let input = container(quick_add_input(state, m, &palette))
        .padding(Padding::from([2, 2]))
        .width(Length::Fill);
    let preview = container(quick_add_preview(state, app, m, &palette))
        .padding(Padding::from([0, 6]))
        .width(Length::Fill);
    // Panel padding (10) plus this inset keeps the rightmost action button the
    // same distance (12 px) from the panel's bottom and right edges.
    let footer = container(quick_add_footer(state, m, &palette))
        .padding(Padding {
            top: 2.0,
            right: 2.0,
            bottom: 2.0,
            left: 6.0,
        })
        .width(Length::Fill);
    let panel: Element<'a, Message> = container(
        column![input, preview, footer]
            .spacing(6.0)
            .width(Length::Fill),
    )
    .width(Length::Fixed(geometry.width))
    .padding(Padding::from([10, 10]))
    .style(quick_add_panel_style(palette))
    .into();
    let panel: Element<'a, Message> = Motion::new(
        opaque(panel),
        Vector::new(0.0, (1.0 - motion.progress.clamp(0.0, 1.0)) * OVERLAY_SLIDE),
    )
    .into();
    let positioned = container(panel)
        .width(Length::Fill)
        .height(Length::Fill)
        .padding(Padding {
            top: geometry.top,
            ..Padding::ZERO
        })
        .align_x(Horizontal::Center)
        .align_y(Vertical::Top);
    let layer = stack![
        backdrop_with_opacity(
            if motion.closing {
                None
            } else {
                Some(Message::QuickAddClose)
            },
            &palette,
            motion.progress,
        ),
        positioned
    ]
    .width(Length::Fill)
    .height(Length::Fill);
    if motion.closing {
        Some(IgnoreInput::new(layer).into())
    } else {
        Some(layer.into())
    }
}

fn quick_add_input<'a>(
    state: &'a QuickAddState,
    m: &'static Messages,
    p: &Palette,
) -> Element<'a, Message> {
    let palette = *p;
    let field = text_input(m.quick_add.placeholder, &state.input)
        .id(quick_add_input_id())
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
        .on_input(Message::QuickAddInputChanged)
        .on_submit(Message::QuickAddSubmit)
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

fn quick_add_footer<'a>(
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
        quick_add_hint(m.quick_add.enter_action, &palette),
        separator(),
        kbd("Esc", &palette),
        quick_add_hint(m.quick_add.escape_action, &palette),
    ]
    .spacing(6.0)
    .align_y(Vertical::Center)
    .width(Length::Fill);
    let actions = row![
        button(
            m.quick_add.open_details,
            ButtonVariant::Outline,
            ButtonSize::Sm,
            Some(Message::QuickAddOpenDetails),
            &palette,
        ),
        button(
            m.quick_add.submit,
            ButtonVariant::Default,
            ButtonSize::Sm,
            can_submit.then_some(Message::QuickAddSubmit),
            &palette,
        ),
    ]
    .spacing(8.0)
    .align_y(Vertical::Center);
    row![hints, actions]
        .spacing(10.0)
        .align_y(Vertical::Center)
        .width(Length::Fill)
        .into()
}

fn quick_add_hint<'a>(label: &'static str, p: &Palette) -> Element<'a, Message> {
    text(label)
        .size(11.0)
        .font(theme::font(Weight::Normal))
        .color(p.muted_foreground)
        .into()
}

fn quick_add_panel_style(p: Palette) -> impl Fn(&Theme) -> container::Style {
    move |_| container::Style {
        text_color: Some(p.popover_foreground),
        background: Some(Background::Color(p.popover)),
        border: Border {
            color: theme::alpha(p.foreground, 0.10),
            width: 1.0,
            radius: RADIUS_XL.into(),
        },
        shadow: theme::shadow::floating_panel(p.dark),
        ..Default::default()
    }
}

pub(super) fn quick_add_input_style(p: Palette, status: InputStatus) -> text_input::Style {
    let border = match status {
        InputStatus::Focused { .. } => p.ink.c500,
        InputStatus::Hovered => theme::alpha(p.input, 0.60),
        InputStatus::Active | InputStatus::Disabled => theme::alpha(p.input, 0.35),
    };
    text_input::Style {
        background: Background::Color(theme::alpha(p.input, 0.22)),
        border: Border {
            color: border,
            width: 1.0,
            radius: RADIUS_MD.into(),
        },
        icon: p.muted_foreground,
        placeholder: p.muted_foreground,
        value: p.foreground,
        selection: p.selection,
    }
}
