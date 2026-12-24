//! List / board / calendar view mode switch in the workspace toolbar.

use iced::alignment::Vertical;
use iced::widget::tooltip::Position;
use iced::widget::{button as iced_button, container, row};
use iced::{Background, Border, Element, Length};

use crate::app::{Message, RelayApp};
use crate::logic::workspace_data::ViewMode;
use crate::logic::workspace_view::WorkspaceView;
use crate::strings::Messages;
use crate::theme::Palette;
use crate::ui::controls::tooltip;
use crate::ui::icons::{Icon, icon};

pub(super) const VIEW_SWITCH_WIDTH: f32 = 88.0;

pub(super) fn view_mode_switch<'a>(
    app: &'a RelayApp,
    view: &WorkspaceView<'_>,
    m: &'static Messages,
    p: &Palette,
) -> Element<'a, Message> {
    let active = view.effective_view_mode;
    let items = [
        (ViewMode::List, Icon::LayoutList, m.task_list.list_view),
        (ViewMode::Board, Icon::Columns3, m.task_list.board_view),
        (
            ViewMode::Calendar,
            if view.is_today_view {
                Icon::CalendarClock
            } else {
                Icon::CalendarDays
            },
            if view.is_today_view {
                m.task_list.timeline
            } else {
                m.task_list.calendar_view
            },
        ),
    ];
    let buttons: Vec<Element<'a, Message>> = items
        .into_iter()
        .map(|(mode, glyph, label)| view_button(app, mode, glyph, label, active == mode, p))
        .collect();
    container(row(buttons).spacing(2.0).align_y(Vertical::Center)).into()
}

fn view_button<'a>(
    _app: &'a RelayApp,
    mode: ViewMode,
    glyph: Icon,
    label: &'a str,
    active: bool,
    p: &Palette,
) -> Element<'a, Message> {
    let palette = *p;
    let icon_color = if active {
        palette.ink.c950
    } else {
        palette.ink.c700
    };
    let button = iced_button(container(icon(glyph, 14.0, icon_color)).center(Length::Fill))
        .width(Length::Fixed(28.0))
        .height(Length::Fixed(28.0))
        .padding(0)
        .on_press(Message::SelectViewMode(mode))
        .style(move |_, status| {
            let hovered = matches!(
                status,
                iced::widget::button::Status::Hovered | iced::widget::button::Status::Pressed
            );
            let background = if active {
                if hovered {
                    palette.ink.c250
                } else {
                    palette.ink.c200
                }
            } else if hovered {
                palette.ink.c150
            } else {
                iced::Color::TRANSPARENT
            };
            iced::widget::button::Style {
                background: Some(Background::Color(background)),
                text_color: palette.ink.c950,
                border: Border::default().rounded(9.0),
                shadow: iced::Shadow::default(),
                snap: true,
            }
        });
    tooltip(button, label, Position::Bottom, p)
}
