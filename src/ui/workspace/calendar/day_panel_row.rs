//! Day-panel task rows and footer action button.

use iced::alignment::Vertical;
use iced::font::Weight;
use iced::widget::{button as iced_button, container, row, text};
use iced::{Background, Border, Element, Length, Padding, Shadow};

use super::super::task_row::{TaskRowTime, task_row_with_time_draggable};
use super::Message;
use crate::app::RelayApp;
use crate::logic::time_format::format_time_value;
use crate::logic::workspace_data::{Task, is_overdue};
use crate::logic::workspace_view::WorkspaceView;
use crate::strings::Messages;
use crate::theme::{self, Palette};
use crate::ui::icons::{Icon, icon};

pub(super) fn day_task_row<'a>(
    app: &'a RelayApp,
    task: &'a Task,
    view: &WorkspaceView<'a>,
    m: &'static Messages,
    p: &Palette,
) -> Element<'a, Message> {
    let overdue = is_overdue(task, &app.today);
    let (label, color) = match task.due_time.as_deref() {
        Some(value) if !value.is_empty() => (
            format_time_value(Some(value), app.settings.locale, app.settings.time_format),
            if overdue { p.destructive } else { p.ink.c700 },
        ),
        _ => (m.common.all_day.to_owned(), p.ink.c700),
    };
    task_row_with_time_draggable(
        app,
        view,
        task,
        m,
        p,
        TaskRowTime {
            label,
            color,
            weight: Weight::Normal,
            width: Length::Fixed(68.0),
        },
    )
}

pub(super) fn new_task_button<'a>(
    date_key: &str,
    label: &'static str,
    p: &Palette,
) -> Element<'a, Message> {
    let palette = *p;
    let date = date_key.to_owned();
    iced_button(
        container(
            row![
                icon(Icon::Plus, 15.0, palette.ink.c950),
                text(label)
                    .size(12.0)
                    .font(theme::font(Weight::Medium))
                    .color(palette.ink.c950),
            ]
            .spacing(8.0)
            .align_y(Vertical::Center),
        )
        .center(Length::Fill),
    )
    .width(Length::Fill)
    .height(Length::Fixed(40.0))
    .padding(Padding {
        top: 0.0,
        bottom: 0.0,
        left: 14.0,
        right: 14.0,
    })
    .on_press(Message::CalendarCreateAt(date, None))
    .style(move |_, status| {
        let hovered = matches!(
            status,
            iced_button::Status::Hovered | iced_button::Status::Pressed
        );
        iced_button::Style {
            background: Some(Background::Color(if hovered {
                palette.ink.c50
            } else {
                palette.background
            })),
            text_color: palette.ink.c950,
            border: Border::default()
                .color(if hovered {
                    palette.ink.c300
                } else {
                    palette.ink.c250
                })
                .width(1.0)
                .rounded(11.0),
            shadow: Shadow::default(),
            snap: true,
        }
    })
    .into()
}
