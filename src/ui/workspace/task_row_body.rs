//! Task row body: title, metadata, and single-line description.

use std::borrow::Cow;

use iced::alignment::Vertical;
use iced::font::Weight;
use iced::widget::{container, row, text};
use iced::{Element, Length, Padding};

use crate::app::Message;
use crate::logic::workspace_data::Task;
use crate::logic::workspace_view::WorkspaceView;
use crate::strings::Messages;
use crate::theme::{self, Palette};
use crate::ui::controls::ellipsis_text;
use crate::ui::icons::{Icon, icon};

pub(super) const TITLE_SIZE: f32 = 13.5;
pub(super) const META_SIZE: f32 = 11.5;
pub(super) fn body_cell<'a>(
    task: &'a Task,
    view: &WorkspaceView<'a>,
    m: &'static Messages,
    p: &Palette,
) -> Element<'a, Message> {
    let title_color = if task.done { p.ink.c700 } else { p.ink.c950 };
    let title = container(ellipsis_text(
        task.title.as_str(),
        TITLE_SIZE,
        theme::font(Weight::Medium),
        title_color,
    ))
    .width(Length::Fill)
    .clip(true);

    let mut meta_parts: Vec<Element<'a, Message>> = Vec::new();
    if !view.is_specific_list_view {
        let mut list_parts: Vec<Element<'a, Message>> = Vec::new();
        if let Some(list) = view.lists_by_id.get(task.list_id.as_str()) {
            list_parts.push(icon(list.icon.icon(), 13.0, p.ink.c700));
            list_parts.push(meta_text(Cow::Borrowed(list.name.as_str()), p));
        } else {
            list_parts.push(meta_text(Cow::Borrowed(m.common.uncategorized), p));
        }
        meta_parts.push(
            row(list_parts)
                .spacing(4.0)
                .align_y(Vertical::Center)
                .into(),
        );
    }
    if !task.subtasks.is_empty() {
        let done_count = task.subtasks.iter().filter(|subtask| subtask.done).count();
        let progress = (m.common.subtask_progress)(done_count, task.subtasks.len());
        meta_parts.push(
            row![
                icon(Icon::ListChecks, 13.0, p.ink.c700),
                meta_text(Cow::Owned(progress), p),
            ]
            .spacing(4.0)
            .align_y(Vertical::Center)
            .into(),
        );
    }
    if !task.description.is_empty() {
        meta_parts.push(
            container(ellipsis_text(
                task.description.as_str(),
                META_SIZE,
                theme::font(Weight::Normal),
                p.ink.c700,
            ))
            .width(Length::Fill)
            .clip(true)
            .into(),
        );
    }

    let mut body_parts: Vec<Element<'a, Message>> = vec![title.into()];
    if !meta_parts.is_empty() {
        body_parts.push(
            container(
                row(meta_parts)
                    .spacing(12.0)
                    .align_y(Vertical::Center)
                    .width(Length::Fill),
            )
            .padding(Padding {
                top: 6.0,
                ..Padding::ZERO
            })
            .width(Length::Fill)
            .into(),
        );
    }
    iced::widget::column(body_parts).width(Length::Fill).into()
}

fn meta_text<'a>(label: Cow<'a, str>, p: &Palette) -> Element<'a, Message> {
    text(label)
        .size(META_SIZE)
        .font(theme::font(Weight::Normal))
        .color(p.ink.c700)
        .wrapping(iced::widget::text::Wrapping::None)
        .into()
}
