//! Subtask checklist, progress bar, and inline add row in the inspector.

use iced::alignment::Vertical;
use iced::font::Weight;
use iced::widget::{button as iced_button, column, container, row, space, text};
use iced::{Background, Border, Element, Length, Padding};

use super::editor_controls::compact_input;
use super::style::{divider, ghost_icon_button};
use crate::app::{Message, RelayApp, inspector_subtask_input_id};
use crate::logic::workspace_data::Task;
use crate::strings::messages;
use crate::theme::{self, Palette};
use crate::ui::controls::{checkbox_only, progress};
use crate::ui::icons::{Icon, icon};

pub(super) fn subtasks_section<'a>(
    app: &'a RelayApp,
    task: &'a Task,
    p: &Palette,
) -> Element<'a, Message> {
    let m = messages(app.settings.locale);
    let state = app.inspector();
    let total = task.subtasks.len();
    let done = task.subtasks.iter().filter(|item| item.done).count();

    let mut header_parts: Vec<Element<'a, Message>> = vec![
        text(m.inspector.subtasks)
            .size(12.5)
            .font(theme::font(Weight::Medium))
            .color(p.ink.c900)
            .into(),
        space().width(Length::Fill).into(),
    ];
    if total > 0 {
        header_parts.push(
            text(format!("{done} / {total}"))
                .size(10.5)
                .font(theme::font(Weight::Normal))
                .color(p.ink.c700)
                .into(),
        );
    }
    let header = row(header_parts)
        .align_y(Vertical::Center)
        .width(Length::Fill);

    let mut parts: Vec<Element<'a, Message>> = vec![header.into()];
    if total > 0 {
        let percentage = (done as f32 / total as f32) * 100.0;
        parts.push(
            container(progress(percentage, p))
                .width(Length::Fill)
                .padding(Padding {
                    top: 10.0,
                    ..Padding::ZERO
                })
                .into(),
        );
        let rows: Vec<Element<'a, Message>> = task
            .subtasks
            .iter()
            .map(|subtask| subtask_row(subtask, p))
            .collect();
        parts.push(
            container(column(rows).spacing(10.0).width(Length::Fill))
                .padding(Padding {
                    top: 14.0,
                    ..Padding::ZERO
                })
                .width(Length::Fill)
                .into(),
        );
    }

    if state.subtask_adding {
        parts.push(add_form(app, p));
    } else {
        parts.push(add_button(m.inspector.add_subtask, p));
    }

    let inner = column(parts).width(Length::Fill);
    container(
        column![
            divider(p.line_subtle),
            container(inner).padding(Padding {
                top: 20.0,
                ..Padding::ZERO
            }),
        ]
        .width(Length::Fill),
    )
    .width(Length::Fill)
    .padding(Padding {
        top: 20.0,
        ..Padding::ZERO
    })
    .into()
}

fn subtask_row<'a>(
    subtask: &'a crate::logic::workspace_data::Subtask,
    p: &Palette,
) -> Element<'a, Message> {
    let toggle_id = subtask.id.clone();
    let delete_id = subtask.id.clone();
    let label_color = if subtask.done { p.ink.c700 } else { p.ink.c850 };
    let label = container(
        text(subtask.title.clone())
            .size(12.0)
            .font(theme::font(Weight::Normal))
            .color(label_color),
    )
    .width(Length::Fill)
    .clip(true);
    let delete = ghost_icon_button(
        icon(Icon::X, 14.0, p.ink.c400),
        22.0,
        6.0,
        Some(Message::InspectorSubtaskDeleted(delete_id)),
        p,
    );
    row![
        checkbox_only(
            subtask.done,
            move |_| Message::InspectorSubtaskToggled(toggle_id.clone()),
            p,
        ),
        label,
        delete,
    ]
    .spacing(10.0)
    .align_y(Vertical::Center)
    .width(Length::Fill)
    .into()
}

fn add_form<'a>(app: &'a RelayApp, p: &Palette) -> Element<'a, Message> {
    let m = messages(app.settings.locale);
    let state = app.inspector();
    let enabled = !state.subtask_title.trim().is_empty();
    let plus_color = if enabled { p.ink.c750 } else { p.ink.c400 };
    let submit = ghost_icon_button(
        icon(Icon::Plus, 16.0, plus_color),
        28.0,
        8.0,
        enabled.then_some(Message::InspectorSubtaskSubmit),
        p,
    );
    let input = compact_input(
        m.inspector.add_subtask_placeholder,
        &state.subtask_title,
        Message::InspectorSubtaskTitleChanged,
        Some(inspector_subtask_input_id()),
        Some(Message::InspectorSubtaskSubmit),
        Length::Fill,
        p,
    );
    container(
        row![input, submit]
            .spacing(6.0)
            .align_y(Vertical::Center)
            .width(Length::Fill),
    )
    .width(Length::Fill)
    .padding(Padding {
        top: 14.0,
        ..Padding::ZERO
    })
    .into()
}

fn add_button<'a>(label: &'a str, p: &Palette) -> Element<'a, Message> {
    let palette = *p;
    let content = row![
        icon(Icon::Plus, 14.0, palette.ink.c750),
        text(label)
            .size(11.5)
            .font(theme::font(Weight::Normal))
            .color(palette.ink.c750),
    ]
    .spacing(6.0)
    .align_y(Vertical::Center);
    let button = iced_button(container(content).center_y(Length::Fill))
        .height(Length::Fixed(32.0))
        .padding(Padding {
            top: 0.0,
            bottom: 0.0,
            left: 8.0,
            right: 8.0,
        })
        .style(move |_, status| {
            let hovered = matches!(
                status,
                iced::widget::button::Status::Hovered | iced::widget::button::Status::Pressed
            );
            iced::widget::button::Style {
                background: hovered.then_some(Background::Color(palette.ink.c150)),
                text_color: if hovered {
                    palette.ink.c950
                } else {
                    palette.ink.c750
                },
                border: Border::default().rounded(9.0),
                shadow: iced::Shadow::default(),
                snap: true,
            }
        })
        .on_press(Message::InspectorSubtaskStart);
    // Web uses `-ml-2 px-2`: shift the pill 8 px left so its text aligns with the section
    // while the hover background keeps equal horizontal padding.
    container(button)
        .padding(Padding {
            top: 8.0,
            bottom: 0.0,
            left: -8.0,
            right: 0.0,
        })
        .into()
}
