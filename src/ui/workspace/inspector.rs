//! Docked task inspector: header, scrollable detail body, and completion footer.

mod completed_editor;
mod due_editor;
mod editor_controls;
mod editors;
mod footer;
mod priority_style;
mod properties;
mod property_options;
mod recurrence_editor;
mod recurrence_end_picker;
mod sheet;
mod style;
mod subtasks;

use iced::alignment::{Horizontal, Vertical};
use iced::font::Weight;
use iced::widget::scrollable::Direction;
use iced::widget::{column, container, row, scrollable, space, stack, text};
use iced::{Background, Element, Length, Padding};

use self::editors::{description_editor, title_editor};
use self::footer::footer;
use self::properties::properties_section;
use self::style::ghost_icon_button;
use self::subtasks::subtasks_section;
use crate::app::{Message, RelayApp};
use crate::logic::layout::ResizeTarget;
use crate::logic::workspace_data::Task;
use crate::strings::{Messages, messages};
use crate::theme::{self, ICON_MD, Palette};
use crate::ui::controls::{ResizeEdge, page_scrollbar, resize_handle, scrollable_style};
use crate::ui::icons::{Icon, icon};
use crate::ui::overlay::{AnchorAlign, dropdown_menu_with_width};

pub(super) use self::sheet::task_sheet_layer;
pub(super) fn inspector_panel<'a>(app: &'a RelayApp, p: &Palette) -> Element<'a, Message> {
    let width = f32::from(app.layout.inspector_width);
    let content = inspector_content(app, p);

    let palette = *p;
    let divider = container(space())
        .width(1.0)
        .height(Length::Fill)
        .style(move |_| container::Style {
            background: Some(Background::Color(palette.ink.c200)),
            ..Default::default()
        });
    let panel = container(
        row![
            divider,
            container(content).width(Length::Fill).height(Length::Fill)
        ]
        .width(Length::Fill)
        .height(Length::Fill),
    )
    .width(Length::Fill)
    .height(Length::Fill);
    let base: Element<'a, Message> = panel.into();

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

pub(super) fn inspector_content<'a>(app: &'a RelayApp, p: &Palette) -> Element<'a, Message> {
    let m = messages(app.settings.locale);
    let header = inspector_header(app, m, p);
    match app.inspector_display_task() {
        Some(task) => {
            let body = container(
                scrollable(
                    container(detail_body(app, task, m, p))
                        .width(Length::Fill)
                        .padding(Padding {
                            top: 4.0,
                            bottom: 20.0,
                            left: 24.0,
                            right: 24.0,
                        }),
                )
                .direction(Direction::Vertical(page_scrollbar()))
                .width(Length::Fill)
                .height(Length::Fill)
                .style(scrollable_style(*p)),
            )
            .width(Length::Fill)
            .height(Length::Fill)
            .padding(Padding {
                top: 2.0,
                bottom: 2.0,
                ..Padding::ZERO
            });
            column![header, body, footer(task, m, p)]
                .width(Length::Fill)
                .height(Length::Fill)
                .into()
        }
        None => column![header, empty_state(m, p)]
            .width(Length::Fill)
            .height(Length::Fill)
            .into(),
    }
}

fn inspector_header<'a>(
    app: &'a RelayApp,
    m: &'static Messages,
    p: &Palette,
) -> Element<'a, Message> {
    let mut actions: Vec<Element<'a, Message>> = Vec::new();
    if app.inspector_display_task().is_some() {
        let trigger = ghost_icon_button(
            icon(Icon::Ellipsis, ICON_MD, p.ink.c700),
            30.0,
            8.0,
            Some(Message::ToggleInspectorMenu),
            p,
        );
        let entries = app.inspector_menu_entries();
        let menu_p = theme::faded(p, app.anchored_menu_fade());
        actions.push(dropdown_menu_with_width(
            trigger,
            app.inspector().menu_open,
            entries,
            Message::CloseInspectorMenu,
            AnchorAlign::End,
            148.0,
            &menu_p,
        ));
        actions.push(ghost_icon_button(
            icon(Icon::X, ICON_MD, p.ink.c700),
            30.0,
            8.0,
            Some(Message::InspectorClose),
            p,
        ));
    }
    let bar = row![
        text(m.inspector.title)
            .size(11.5)
            .font(theme::font(Weight::Medium))
            .color(p.ink.c700),
        space().width(Length::Fill),
        row(actions).spacing(2.0).align_y(Vertical::Center),
    ]
    .align_y(Vertical::Center)
    .width(Length::Fill);
    container(bar)
        .width(Length::Fill)
        .height(Length::Fixed(48.0))
        .padding(Padding {
            top: 0.0,
            bottom: 0.0,
            left: 24.0,
            right: 8.0,
        })
        .align_y(Vertical::Center)
        .into()
}

fn empty_state<'a>(m: &'static Messages, p: &Palette) -> Element<'a, Message> {
    container(
        column![
            icon(Icon::ListChecks, 20.0, p.ink.c400),
            text(m.inspector.empty)
                .size(12.0)
                .font(theme::font(Weight::Normal))
                .color(p.ink.c700),
        ]
        .spacing(8.0)
        .align_x(Horizontal::Center),
    )
    .width(Length::Fill)
    .height(Length::Fill)
    .center_x(Length::Fill)
    .center_y(Length::Fill)
    .padding(Padding::from([0, 24]))
    .into()
}

fn detail_body<'a>(
    app: &'a RelayApp,
    task: &'a Task,
    m: &'static Messages,
    p: &Palette,
) -> Element<'a, Message> {
    let title = title_editor(app, task, p);
    let description = description_editor(app, task, m, p);
    let properties = container(properties_section(app, task, p))
        .width(Length::Fill)
        .padding(Padding {
            top: 16.0,
            ..Padding::ZERO
        });
    let subtasks = subtasks_section(app, task, p);
    column![title, description, properties, subtasks]
        .width(Length::Fill)
        .into()
}
