//! Task list row: status glyph, title, metadata, and right-aligned time column.

use iced::alignment::{Horizontal, Vertical};
use iced::font::Weight;
use iced::widget::{button as iced_button, container, row, space, stack, text};
use iced::{Background, Border, Color, Element, Length, Padding};

use super::status_icon::status_icon;
use super::task_row_body::body_cell;
use crate::app::{Message, RelayApp};
use crate::logic::layout;
use crate::logic::task_row::derive_task_row_time_on;
use crate::logic::workspace_data::{SortKey, Task};
use crate::logic::workspace_view::WorkspaceView;
use crate::strings::Messages;
use crate::theme::{self, Palette};
use crate::ui::controls::press_surface;
use crate::ui::icons::{Icon, icon};

const ROW_RADIUS: f32 = 10.0;
const TIME_SIZE: f32 = 11.5;

pub(super) struct TaskRowTime {
    pub label: String,
    pub color: Color,
    pub weight: Weight,
    pub width: Length,
}

pub(super) fn task_row<'a>(
    app: &'a RelayApp,
    view: &WorkspaceView<'a>,
    task: &'a Task,
    today_date: chrono::NaiveDate,
    m: &'static Messages,
    p: &Palette,
) -> Element<'a, Message> {
    let time = derive_task_row_time_on(
        task,
        view,
        &app.today,
        today_date,
        app.settings.locale,
        app.settings.date_format,
        app.settings.time_format,
    );
    let time = time.show.then(|| TaskRowTime {
        label: time.label,
        color: if time.prominent {
            p.ink.c950
        } else {
            p.ink.c700
        },
        weight: if time.prominent {
            Weight::Medium
        } else {
            Weight::Normal
        },
        width: list_time_width(view),
    });
    task_row_inner(app, view, task, m, p, time, false)
}

pub(super) fn task_row_with_time_draggable<'a>(
    app: &'a RelayApp,
    view: &WorkspaceView<'a>,
    task: &'a Task,
    m: &'static Messages,
    p: &Palette,
    time: TaskRowTime,
) -> Element<'a, Message> {
    task_row_inner(app, view, task, m, p, Some(time), true)
}

fn task_row_inner<'a>(
    app: &'a RelayApp,
    view: &WorkspaceView<'a>,
    task: &'a Task,
    m: &'static Messages,
    p: &Palette,
    time: Option<TaskRowTime>,
    calendar_drag: bool,
) -> Element<'a, Message> {
    let selected = app.selected_task_id() == Some(task.id.as_str());
    let batch_selected = app.is_batch_selected(&task.id);
    let wide = app.window_width() >= layout::COMPACT_MIN_WIDTH;
    let task_id = task.id.clone();
    let toggle_id = task.id.clone();
    let done = task.done;
    let priority = task.priority;
    let body = body_cell(task, view, m, p);
    let lead: Element<'a, Message> = if batch_selected {
        container(icon(Icon::Check, 14.0, p.ink.c950))
            .width(Length::Fixed(18.0))
            .align_x(Horizontal::Center)
            .into()
    } else {
        space().width(Length::Fixed(18.0)).into()
    };
    let mut cells: Vec<Element<'a, Message>> = vec![lead, body];
    if let Some(time) = time {
        cells.push(time_cell(time));
    }
    let content = row(cells)
        .spacing(12.0)
        .align_y(Vertical::Center)
        .width(Length::Fill);

    let palette = *p;
    let padded = container(content)
        .width(Length::Fill)
        .center_y(Length::Fill);
    let padding = Padding {
        top: 10.0,
        bottom: 10.0,
        left: if wide { 12.0 } else { 0.0 },
        right: if wide { 12.0 } else { 4.0 },
    };
    let base: Element<'a, Message> = if calendar_drag {
        press_surface(
            container(padded).padding(padding),
            selected,
            wide,
            p,
            app.calendar_drag_active(),
            ROW_RADIUS,
            move |cursor, local, width| {
                Message::CalendarTaskPressed(task_id.clone(), cursor, local, width)
            },
        )
    } else {
        iced_button(padded)
            .width(Length::Fill)
            .padding(padding)
            .style(move |_, status| {
                let hovered = matches!(
                    status,
                    iced::widget::button::Status::Hovered | iced::widget::button::Status::Pressed
                );
                let background = if (selected || batch_selected) && wide {
                    if hovered {
                        palette.ink.c200
                    } else {
                        palette.ink.c150
                    }
                } else if hovered && !selected && !batch_selected {
                    palette.canvas
                } else {
                    Color::TRANSPARENT
                };
                iced::widget::button::Style {
                    background: Some(Background::Color(background)),
                    text_color: palette.ink.c950,
                    border: Border::default().rounded(ROW_RADIUS),
                    shadow: iced::Shadow::default(),
                    snap: true,
                }
            })
            .on_press(Message::SelectTask(task_id))
            .into()
    };

    let status_button: Element<'a, Message> =
        iced_button(container(status_icon(done, priority, 18.0, p)).center(Length::Fill))
            .width(Length::Fixed(24.0))
            .height(Length::Fixed(24.0))
            .padding(0)
            .style(move |_, status| {
                let hovered = matches!(
                    status,
                    iced::widget::button::Status::Hovered | iced::widget::button::Status::Pressed
                );
                let background = if !hovered {
                    Color::TRANSPARENT
                } else if selected && wide {
                    palette.ink.c200
                } else {
                    palette.canvas
                };
                iced::widget::button::Style {
                    background: Some(Background::Color(background)),
                    text_color: palette.ink.c950,
                    border: Border::default().rounded(7.0),
                    shadow: iced::Shadow::default(),
                    snap: true,
                }
            })
            .on_press(Message::ToggleTask(toggle_id))
            .into();

    let overlay: Element<'a, Message> = container(status_button)
        .width(Length::Fill)
        .height(Length::Fill)
        .padding(Padding {
            left: if wide { 9.0 } else { 0.0 },
            ..Padding::ZERO
        })
        .align_x(Horizontal::Left)
        .align_y(Vertical::Center)
        .into();

    let surface: Element<'a, Message> = stack![base, overlay]
        .width(Length::Fill)
        .height(Length::Shrink)
        .into();
    super::context_menu::task_context_trigger(&task.id, surface)
}

fn list_time_width(view: &WorkspaceView<'_>) -> Length {
    let time_only = view.is_today_view && view.active_sort_by == SortKey::Due;
    if time_only {
        Length::Shrink
    } else if view.active_sort_by == SortKey::Due {
        Length::Fixed(68.0)
    } else {
        Length::Fixed(94.0)
    }
}

fn time_cell<'a>(time: TaskRowTime) -> Element<'a, Message> {
    container(
        text(time.label)
            .size(TIME_SIZE)
            .font(theme::font(time.weight))
            .color(time.color)
            .wrapping(iced::widget::text::Wrapping::None),
    )
    .width(time.width)
    .height(Length::Fixed(26.0))
    .align_x(Horizontal::Right)
    .align_y(Vertical::Center)
    .into()
}
