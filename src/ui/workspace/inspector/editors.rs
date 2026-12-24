//! Inline title and description editors inside the docked inspector body.

use iced::alignment::Horizontal;
use iced::font::Weight;
use iced::widget::{button as iced_button, container, text, text_input as iced_text_input};
use iced::{Background, Border, Color, Element, Length, Padding};

use crate::app::{Message, RelayApp, inspector_title_input_id};
use crate::logic::workspace_data::Task;
use crate::strings::Messages;
use crate::theme::{self, Palette};
use crate::ui::controls::text_editor_with_id;

pub(super) fn title_editor<'a>(
    app: &'a RelayApp,
    task: &'a Task,
    p: &Palette,
) -> Element<'a, Message> {
    if let Some(draft) = app.inspector().title_draft.as_deref() {
        let palette = *p;
        return iced_text_input("", draft)
            .id(inspector_title_input_id())
            .padding(Padding {
                top: 4.0,
                bottom: 4.0,
                left: 2.0,
                right: 2.0,
            })
            .size(19.0)
            .font(theme::font(Weight::Medium))
            .width(Length::Fill)
            .on_input(Message::InspectorTitleChanged)
            .on_submit(Message::InspectorTitleSubmit)
            .style(move |_, status| {
                let focused = matches!(status, iced_text_input::Status::Focused { .. });
                iced_text_input::Style {
                    background: Background::Color(palette.ink.c100),
                    border: Border {
                        color: if focused {
                            theme::alpha(palette.ink.c950, 0.10)
                        } else {
                            Color::TRANSPARENT
                        },
                        width: 2.0,
                        radius: 8.0.into(),
                    },
                    icon: palette.muted_foreground,
                    placeholder: palette.muted_foreground,
                    value: palette.ink.c950,
                    selection: palette.selection,
                }
            })
            .into();
    }
    let palette = *p;
    iced_button(
        container(
            text(task.title.clone())
                .size(19.0)
                .font(theme::font(Weight::Medium))
                .color(palette.ink.c950),
        )
        .width(Length::Fill)
        .align_x(Horizontal::Left),
    )
    .width(Length::Fill)
    .padding(Padding {
        top: 4.0,
        bottom: 4.0,
        left: 2.0,
        right: 2.0,
    })
    .style(move |_, status| {
        let hovered = matches!(
            status,
            iced::widget::button::Status::Hovered | iced::widget::button::Status::Pressed
        );
        iced::widget::button::Style {
            background: hovered.then_some(Background::Color(palette.ink.c100)),
            text_color: palette.ink.c950,
            border: Border::default().rounded(8.0),
            shadow: iced::Shadow::default(),
            snap: true,
        }
    })
    .on_press(Message::InspectorTitleStart)
    .into()
}

pub(super) fn description_editor<'a>(
    app: &'a RelayApp,
    task: &'a Task,
    m: &'static Messages,
    p: &Palette,
) -> Element<'a, Message> {
    if let Some(content) = app.inspector().description_draft.as_ref() {
        return container(text_editor_with_id(
            content,
            m.inspector.description_placeholder,
            Message::InspectorDescriptionAction,
            crate::app::RelayApp::description_editor_id(),
            p,
        ))
        .width(Length::Fill)
        .padding(Padding {
            top: 8.0,
            ..Padding::ZERO
        })
        .into();
    }
    let palette = *p;
    let has_description = !task.description.is_empty();
    let label = if has_description {
        task.description.clone()
    } else {
        m.inspector.no_description.to_string()
    };
    let color = if has_description {
        palette.ink.c750
    } else {
        palette.ink.c700
    };
    iced_button(
        container(
            text(label)
                .size(12.5)
                .font(theme::font(Weight::Normal))
                .color(color),
        )
        .width(Length::Fill)
        .align_x(Horizontal::Left),
    )
    .width(Length::Fill)
    .padding(Padding {
        top: 4.0,
        bottom: 4.0,
        left: 2.0,
        right: 2.0,
    })
    .style(move |_, status| {
        let hovered = matches!(
            status,
            iced::widget::button::Status::Hovered | iced::widget::button::Status::Pressed
        );
        iced::widget::button::Style {
            background: hovered.then_some(Background::Color(palette.ink.c100)),
            text_color: palette.ink.c750,
            border: Border::default().rounded(8.0),
            shadow: iced::Shadow::default(),
            snap: true,
        }
    })
    .on_press(Message::InspectorDescriptionStart)
    .into()
}
