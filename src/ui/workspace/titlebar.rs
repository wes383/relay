//! 38 px custom window title bar and outer window shell composition.

use iced::alignment::{Horizontal, Vertical};
use iced::font::Weight;
use iced::widget::{Stack, column, container, mouse_area, row, space, text};
use iced::{Background, Element, Length, Padding};

use super::titlebar_controls::{
    WindowControlKind, history_action, icon_action, window_control_button,
};
use crate::app::{Message, RelayApp};
use crate::logic::layout::LayoutTier;
use crate::logic::titlebar::TITLEBAR_HEIGHT;
use crate::strings::{APP_NAME, Messages, messages};
use crate::theme::{self, Palette};
use crate::ui::icons::Icon;

pub(crate) fn window_shell_view<'a>(
    app: &'a RelayApp,
    p: &Palette,
    body: Element<'a, Message>,
) -> Element<'a, Message> {
    let palette = *p;
    let bar = titlebar_bar(app, &palette);
    let layout_column = column![
        bar,
        container(body).width(Length::Fill).height(Length::Fill),
    ]
    .width(Length::Fill)
    .height(Length::Fill);

    let content: Element<'a, Message> = if app.window_maximized() {
        layout_column.into()
    } else {
        Stack::with_children([
            layout_column.into(),
            super::titlebar_resize::resize_overlay(),
        ])
        .width(Length::Fill)
        .height(Length::Fill)
        .into()
    };

    container(content)
        .width(Length::Fill)
        .height(Length::Fill)
        .style(move |_| container::Style {
            background: Some(Background::Color(palette.canvas)),
            ..Default::default()
        })
        .into()
}

fn titlebar_bar<'a>(app: &'a RelayApp, p: &Palette) -> Element<'a, Message> {
    let palette = *p;
    let m = messages(app.settings.locale);
    let bar_row = container(
        row![left_section(app, m, p), right_section(app, m, p)]
            .align_y(Vertical::Center)
            .width(Length::Fill),
    )
    .width(Length::Fill)
    .height(Length::Fixed(TITLEBAR_HEIGHT))
    .padding(Padding {
        left: 10.0,
        right: 0.0,
        top: 0.0,
        bottom: 0.0,
    })
    .style(move |_| container::Style {
        background: Some(Background::Color(palette.canvas)),
        ..Default::default()
    });

    let area = mouse_area(bar_row)
        .on_press(Message::WindowTitlePressed)
        .on_move(Message::WindowTitlePointerMoved)
        .on_release(Message::WindowTitleReleased)
        .on_double_click(Message::WindowTitleDoubleClicked)
        .on_right_press(Message::WindowTitleSystemMenu);

    container(area)
        .width(Length::Fill)
        .height(Length::Fixed(TITLEBAR_HEIGHT))
        .into()
}

fn nav_toggle(
    narrow: bool,
    mobile_open: bool,
    sidebar_collapsed: bool,
    m: &'static Messages,
) -> (Icon, Message, &'static str) {
    if narrow {
        if mobile_open {
            (Icon::Menu, Message::MobileNavClose, m.workspace.close_nav)
        } else {
            (Icon::Menu, Message::MobileNavOpen, m.workspace.navigation)
        }
    } else if sidebar_collapsed {
        (Icon::PanelLeft, Message::ToggleSidebar, m.sidebar.expand)
    } else {
        (Icon::PanelLeft, Message::ToggleSidebar, m.sidebar.collapse)
    }
}

fn left_section<'a>(app: &'a RelayApp, m: &'static Messages, p: &Palette) -> Element<'a, Message> {
    let palette = *p;
    let narrow = app.tier() == LayoutTier::Narrow;
    let (icon, message, tip) = nav_toggle(
        narrow,
        app.mobile_nav_open(),
        app.layout.sidebar_collapsed,
        m,
    );
    let toggle = icon_action(icon, tip, message, p);

    let brand = container(
        text(APP_NAME)
            .size(13.5)
            .font(theme::brand_font())
            .color(p.ink.c950),
    )
    .padding(Padding {
        left: 2.0,
        right: 2.0,
        ..Padding::ZERO
    });

    let separator = container(space())
        .width(Length::Fixed(1.0))
        .height(Length::Fixed(12.0))
        .style(move |_| container::Style {
            background: Some(Background::Color(palette.ink.c250)),
            ..Default::default()
        });

    let (label, count) = app.titlebar_context();
    let mut context_parts: Vec<Element<'a, Message>> = vec![
        container(
            text(label)
                .size(12.0)
                .font(theme::font(Weight::Medium))
                .color(p.ink.c750)
                .wrapping(iced::widget::text::Wrapping::None),
        )
        .max_width(170.0)
        .clip(true)
        .into(),
    ];
    if let Some(count) = count {
        context_parts.push(
            text((m.topbar.titlebar_count)(count))
                .size(11.0)
                .color(p.muted_foreground)
                .wrapping(iced::widget::text::Wrapping::None)
                .into(),
        );
    }
    let context = container(row(context_parts).spacing(7.0).align_y(Vertical::Center))
        .max_width(230.0)
        .padding(Padding {
            left: 2.0,
            ..Padding::ZERO
        });

    let (back_shortcut, forward_shortcut) = if cfg!(target_os = "macos") {
        ("Cmd [", "Cmd ]")
    } else {
        ("Alt ←", "Alt →")
    };
    let history = row![
        history_action(
            Icon::ArrowLeft,
            m.topbar.history_back,
            back_shortcut,
            Message::NavigateBack,
            app.can_navigate_back(),
            p,
        ),
        history_action(
            Icon::ArrowRight,
            m.topbar.history_forward,
            forward_shortcut,
            Message::NavigateForward,
            app.can_navigate_forward(),
            p,
        ),
    ]
    .spacing(2.0)
    .align_y(Vertical::Center);

    let mut items: Vec<Element<'a, Message>> = vec![toggle, brand.into(), history.into()];
    if !narrow {
        items.push(separator.into());
        items.push(context.into());
    }
    let content = row(items).spacing(8.0).align_y(Vertical::Center);
    container(content)
        .width(Length::Fill)
        .align_x(Horizontal::Left)
        .align_y(Vertical::Center)
        .into()
}

fn right_section<'a>(app: &'a RelayApp, m: &'static Messages, p: &Palette) -> Element<'a, Message> {
    let maximized = app.window_maximized();
    let controls = row![
        window_control_button(WindowControlKind::Minimize, maximized, m, p),
        window_control_button(WindowControlKind::Maximize, maximized, m, p),
        window_control_button(WindowControlKind::Close, maximized, m, p),
    ]
    .spacing(0.0)
    .align_y(Vertical::Center);

    container(controls)
        .width(Length::Fill)
        .align_x(Horizontal::Right)
        .align_y(Vertical::Center)
        .into()
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::logic::i18n::Locale;

    #[test]
    fn narrow_titlebar_hamburger_toggles_mobile_nav() {
        let m = messages(Locale::Zh);
        assert!(matches!(
            nav_toggle(true, false, false, m).1,
            Message::MobileNavOpen
        ));
        assert!(matches!(
            nav_toggle(true, true, false, m).1,
            Message::MobileNavClose
        ));
        assert!(matches!(
            nav_toggle(false, false, true, m).1,
            Message::ToggleSidebar
        ));
    }
}
