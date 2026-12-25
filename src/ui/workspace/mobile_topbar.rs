//! Mobile topbar shown below the Narrow layout breakpoint.

use iced::alignment::{Horizontal, Vertical};
use iced::font::Weight;
use iced::widget::{button as iced_button, column, container, row, space};
use iced::{Background, Border, Color, Element, Length, Padding};

use super::sidebar_style::mobile_action_button;
use crate::app::{Message, RelayApp, ToolbarMenu};
use crate::strings::messages;
use crate::theme::{self, Palette};
use crate::ui::controls::{ellipsis_text, tooltip};
use crate::ui::icons::{Icon, icon};
use crate::ui::overlay::{AnchorAlign, dropdown_menu_with_width};

const TOPBAR_HEIGHT: f32 = 55.0;
const BUTTON_SIZE: f32 = 36.0;
const BUTTON_RADIUS: f32 = 11.0;
const MENU_WIDTH: f32 = 136.0;

pub(super) fn mobile_topbar<'a>(
    app: &'a RelayApp,
    view: &crate::logic::workspace_view::WorkspaceView<'_>,
    p: &Palette,
) -> Element<'a, Message> {
    let m = messages(app.settings.locale);
    let palette = *p;
    let menu_p = theme::faded(p, app.anchored_menu_fade());

    let hamburger = tooltip(
        mobile_action_button(
            icon(Icon::Menu, 18.0, p.ink.c900),
            BUTTON_SIZE,
            BUTTON_RADIUS,
            p.ink.c900,
            p.ink.c150,
            p.ink.c200,
            Message::MobileNavOpen,
        ),
        m.topbar.open_menu_aria,
        iced::widget::tooltip::Position::Bottom,
        p,
    );

    let title = container(ellipsis_text(
        view.view_label.clone(),
        13.0,
        theme::font(Weight::Medium),
        p.ink.c950,
    ))
    .width(Length::Fill)
    .padding(Padding {
        left: 2.0,
        right: 2.0,
        ..Padding::ZERO
    });

    let mut controls: Vec<Element<'a, Message>> = Vec::new();
    if view.grouping_enabled {
        let entries = app.toolbar_menu_entries(ToolbarMenu::Group);
        let trigger = topbar_icon_button(
            Icon::Layers,
            17.0,
            p.ink.c800,
            Message::ToggleToolbarMenu(ToolbarMenu::Group),
            p,
        );
        controls.push(dropdown_menu_with_width(
            trigger,
            app.toolbar_menu() == Some(ToolbarMenu::Group),
            entries,
            Message::CloseToolbarMenu,
            AnchorAlign::End,
            MENU_WIDTH,
            &menu_p,
        ));
    }

    let sort_entries = app.toolbar_menu_entries(ToolbarMenu::Sort);
    let sort_trigger = topbar_icon_button(
        Icon::ArrowUpDown,
        17.0,
        p.ink.c800,
        Message::ToggleToolbarMenu(ToolbarMenu::Sort),
        p,
    );
    controls.push(dropdown_menu_with_width(
        sort_trigger,
        app.toolbar_menu() == Some(ToolbarMenu::Sort),
        sort_entries,
        Message::CloseToolbarMenu,
        AnchorAlign::End,
        MENU_WIDTH,
        &menu_p,
    ));

    let search = tooltip(
        topbar_icon_button(
            Icon::Search,
            17.0,
            p.ink.c800,
            Message::CommandPaletteOpen,
            p,
        ),
        m.topbar.search_aria,
        iced::widget::tooltip::Position::Bottom,
        p,
    );
    controls.push(search);

    let new_task_glyph = container(icon(Icon::SquarePen, 16.0, p.ink.c900)).center(Length::Fill);
    let new_task = iced_button(new_task_glyph)
        .width(Length::Fixed(BUTTON_SIZE))
        .height(Length::Fixed(BUTTON_SIZE))
        .padding(0)
        .on_press(Message::StartNewTask)
        .style(move |_, status| {
            let (background, border_color) = match status {
                iced_button::Status::Hovered => (palette.ink.c50, palette.ink.c300),
                iced_button::Status::Pressed => (palette.ink.c150, palette.ink.c300),
                _ => (palette.background, palette.ink.c250),
            };
            iced_button::Style {
                background: Some(Background::Color(background)),
                text_color: palette.ink.c900,
                border: Border::default()
                    .rounded(BUTTON_RADIUS)
                    .width(1.0)
                    .color(border_color),
                shadow: iced::Shadow::default(),
                snap: true,
            }
        });
    controls.push(tooltip(
        new_task,
        m.topbar.new_task_aria,
        iced::widget::tooltip::Position::Bottom,
        p,
    ));

    let bar = container(
        row![
            hamburger,
            title,
            row(controls).spacing(2.0).align_y(Vertical::Center),
        ]
        .spacing(4.0)
        .align_y(Vertical::Center)
        .width(Length::Fill),
    )
    .width(Length::Fill)
    .height(Length::Fixed(TOPBAR_HEIGHT))
    .padding(Padding {
        top: 0.0,
        bottom: 0.0,
        left: 8.0,
        right: 8.0,
    })
    .align_x(Horizontal::Left)
    .align_y(Vertical::Center);
    let divider = container(space())
        .width(Length::Fill)
        .height(Length::Fixed(1.0))
        .style(move |_| container::Style {
            background: Some(Background::Color(palette.ink.c200)),
            ..Default::default()
        });
    column![bar, divider]
        .width(Length::Fill)
        .height(Length::Shrink)
        .into()
}

fn topbar_icon_button<'a>(
    glyph: Icon,
    icon_size: f32,
    tint: Color,
    on_press: Message,
    p: &Palette,
) -> Element<'a, Message> {
    mobile_action_button(
        icon(glyph, icon_size, tint),
        BUTTON_SIZE,
        BUTTON_RADIUS,
        tint,
        p.ink.c150,
        p.ink.c200,
        on_press,
    )
}
