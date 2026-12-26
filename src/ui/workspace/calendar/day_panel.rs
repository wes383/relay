//! Calendar day-list side panel replacing the inspector while a date is focused.

use iced::alignment::{Horizontal, Vertical};
use iced::font::Weight;
use iced::widget::scrollable::Direction;
use iced::widget::tooltip::Position;
use iced::widget::{button as iced_button, column, container, row, scrollable, space, stack, text};
use iced::{Background, Border, Color, Element, Length, Padding, Shadow};

use super::Message;
use super::day_panel_row::{day_task_row, new_task_button};
use crate::app::RelayApp;
use crate::logic::date_format::{DateWithWeekdayOptions, format_date_with_weekday};
use crate::logic::layout::ResizeTarget;
use crate::logic::workspace_data::Task;
use crate::logic::workspace_view::WorkspaceView;
use crate::strings::messages;
use crate::theme::{self, Palette};
use crate::ui::controls::{ResizeEdge, page_scrollbar, resize_handle, scrollable_style, tooltip};
use crate::ui::icons::{Icon, icon};

pub(crate) fn calendar_day_panel<'a>(
    app: &'a RelayApp,
    view: &WorkspaceView<'a>,
    p: &Palette,
) -> Element<'a, Message> {
    let Some(date_key) = app.calendar_day_panel_date() else {
        return space().width(Length::Fixed(0.0)).into();
    };
    let content = calendar_day_panel_content_for(app, view, date_key, p);
    let palette = *p;
    let divider = container(space())
        .width(Length::Fixed(1.0))
        .height(Length::Fill)
        .style(move |_| container::Style {
            background: Some(Background::Color(palette.ink.c200)),
            ..container::Style::default()
        });
    let base: Element<'a, Message> = container(
        row![
            divider,
            container(content).width(Length::Fill).height(Length::Fill)
        ]
        .width(Length::Fill)
        .height(Length::Fill),
    )
    .width(Length::Fill)
    .height(Length::Fill)
    .into();
    let width = f32::from(app.layout.inspector_width);
    let handle = resize_handle(
        ResizeEdge::Left,
        8.0,
        app.is_resizing(ResizeTarget::Inspector),
        0.0,
        0.0,
        |point| Message::ResizeStart(ResizeTarget::Inspector, point.x),
        p,
    );
    let overlay: Element<'a, Message> = container(handle)
        .width(Length::Fill)
        .height(Length::Fill)
        .align_x(Horizontal::Left)
        .into();
    stack![base, overlay]
        .width(Length::Fixed(width))
        .height(Length::Fill)
        .into()
}

/// Day panel body without the docked divider/resize chrome, used by the narrow
/// side sheet layer.
pub(crate) fn calendar_day_panel_content<'a>(
    app: &'a RelayApp,
    view: &WorkspaceView<'a>,
    p: &Palette,
) -> Element<'a, Message> {
    let Some(date_key) = app.calendar_day_panel_date() else {
        return space().width(Length::Fixed(0.0)).into();
    };
    calendar_day_panel_content_for(app, view, date_key, p)
}

fn calendar_day_panel_content_for<'a>(
    app: &'a RelayApp,
    view: &WorkspaceView<'a>,
    date_key: &'a str,
    p: &Palette,
) -> Element<'a, Message> {
    let m = messages(app.settings.locale);
    let mut tasks: Vec<&'a Task> = view
        .scope_tasks
        .iter()
        .copied()
        .filter(|task| task.due_date.as_deref() == Some(date_key))
        .collect();
    crate::logic::calendar::sort_calendar_tasks(&mut tasks);
    let locale = app.settings.locale;
    let date_order = app.settings.date_format;
    let title_date = format_date_with_weekday(
        date_key,
        locale,
        date_order,
        DateWithWeekdayOptions::default(),
    );
    let header = container(
        row![
            text(m.day_panel.title)
                .size(11.5)
                .font(theme::font(Weight::Medium))
                .color(p.ink.c700),
            space().width(Length::Fill),
            close_button(m.day_panel.close, p),
        ]
        .width(Length::Fill)
        .align_y(Vertical::Center),
    )
    .width(Length::Fill)
    .height(Length::Fixed(48.0))
    .padding(Padding {
        top: 0.0,
        bottom: 0.0,
        left: 24.0,
        right: 8.0,
    })
    .align_y(Vertical::Center);

    let date_section = container(
        column![
            text(title_date)
                .size(19.0)
                .font(theme::font(Weight::Medium))
                .color(p.ink.c950),
            text((m.day_panel.count)(tasks.len()))
                .size(11.0)
                .color(p.ink.c700),
        ]
        .spacing(2.0)
        .width(Length::Fill),
    )
    .width(Length::Fill)
    .padding(Padding {
        top: 4.0,
        bottom: 12.0,
        left: 24.0,
        right: 24.0,
    });

    let list: Element<'a, Message> = if tasks.is_empty() {
        container(text(m.day_panel.empty).size(12.0).color(p.ink.c700))
            .width(Length::Fill)
            .center_x(Length::Fill)
            .padding(Padding {
                top: 32.0,
                bottom: 32.0,
                left: 12.0,
                right: 12.0,
            })
            .into()
    } else {
        let mut rows = column![].spacing(2.0).width(Length::Fill);
        for task in &tasks {
            rows = rows.push(day_task_row(app, task, view, m, p));
        }
        scrollable(container(rows).padding(Padding {
            top: 0.0,
            bottom: 20.0,
            left: 12.0,
            right: 12.0,
        }))
        .direction(Direction::Vertical(page_scrollbar()))
        .width(Length::Fill)
        .height(Length::Fill)
        .style(scrollable_style(*p))
        .into()
    };

    let new_task = new_task_button(date_key, m.common.new_task, p);
    let palette = *p;
    let footer = container(new_task)
        .width(Length::Fill)
        .padding(16.0)
        .style(move |_| container::Style {
            background: Some(Background::Color(palette.background)),
            ..container::Style::default()
        });

    column![header, date_section, list, footer]
        .width(Length::Fill)
        .height(Length::Fill)
        .into()
}

fn close_button<'a>(label: &'a str, p: &Palette) -> Element<'a, Message> {
    let palette = *p;
    let button = iced_button(container(icon(Icon::X, 16.0, palette.ink.c700)).center(Length::Fill))
        .width(Length::Fixed(28.0))
        .height(Length::Fixed(28.0))
        .padding(0)
        .on_press(Message::CalendarDayPanelClose)
        .style(move |_, status| {
            let hovered = matches!(
                status,
                iced_button::Status::Hovered | iced_button::Status::Pressed
            );
            iced_button::Style {
                background: Some(Background::Color(if hovered {
                    palette.ink.c150
                } else {
                    Color::TRANSPARENT
                })),
                text_color: palette.ink.c950,
                border: Border::default().rounded(8.0),
                shadow: Shadow::default(),
                snap: true,
            }
        });
    tooltip(button, label, Position::Bottom, p)
}
