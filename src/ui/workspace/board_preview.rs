//! Tilted canvas drag preview for board cards (fixed content-driven height).

use iced::widget::canvas::Canvas;
use iced::{Color, Element, Length};

use super::board_preview_text::{approx_width, flatten, truncate_line, wrap_two_lines};
use crate::app::{Message, RelayApp};
use crate::logic::task_row::derive_task_row_time;
use crate::logic::workspace_data::{SortKey, Task, TaskPriority};
use crate::logic::workspace_view::WorkspaceView;
use crate::strings::Messages;
use crate::theme::Palette;

pub(super) const PREVIEW_MARGIN_X: f32 = 32.0;
pub(super) const PREVIEW_MARGIN_TOP: f32 = 16.0;
pub(super) const PREVIEW_MARGIN_BOTTOM: f32 = 46.0;

const CARD_PAD_X: f32 = 12.0;
const CARD_PAD_Y: f32 = 10.0;
const TITLE_ROW_HEIGHT: f32 = 20.0;
const CONTENT_INSET: f32 = 28.0;
const DESC_TOP: f32 = 6.0;
const DESC_LINE_HEIGHT: f32 = 16.0;
const META_TOP: f32 = 8.0;
const META_LINE_HEIGHT: f32 = 14.0;

pub(super) struct MetaText {
    pub(super) text: String,
    pub(super) color: Color,
    pub(super) prominent: bool,
}

pub(super) struct PreviewCard {
    pub(super) width: f32,
    pub(super) card_height: f32,
    pub(super) title: String,
    pub(super) description: Vec<String>,
    pub(super) done: bool,
    pub(super) ring_color: Color,
    pub(super) meta_left: Option<String>,
    pub(super) meta_right: Option<MetaText>,
    pub(super) palette: Palette,
}

pub(super) fn preview_canvas_size(
    app: &RelayApp,
    view: &WorkspaceView<'_>,
    task: &Task,
    m: &'static Messages,
    p: &Palette,
    width: f32,
) -> (f32, f32) {
    let card = PreviewCard::new(app, view, task, m, p, width);
    (card.canvas_width(), card.canvas_height())
}

pub(super) fn preview_card<'a>(
    app: &'a RelayApp,
    view: &WorkspaceView<'_>,
    task: &Task,
    m: &'static Messages,
    p: &Palette,
    width: f32,
) -> Element<'a, Message> {
    let card = PreviewCard::new(app, view, task, m, p, width);
    let canvas_width = card.canvas_width();
    let canvas_height = card.canvas_height();
    Canvas::new(card)
        .width(Length::Fixed(canvas_width))
        .height(Length::Fixed(canvas_height))
        .into()
}

impl PreviewCard {
    fn new(
        app: &RelayApp,
        view: &WorkspaceView<'_>,
        task: &Task,
        m: &'static Messages,
        p: &Palette,
        width: f32,
    ) -> Self {
        let palette = *p;
        let content_width = (width - 2.0 * CARD_PAD_X - CONTENT_INSET).max(1.0);
        let title = truncate_line(&flatten(&task.title), content_width, 12.5);
        let description = if task.description.trim().is_empty() {
            Vec::new()
        } else {
            wrap_two_lines(&flatten(&task.description), content_width, 11.0)
        };

        let time = derive_task_row_time(
            task,
            view,
            &app.today,
            app.settings.locale,
            app.settings.date_format,
            app.settings.time_format,
        );
        let show_list = !view.is_specific_list_view;
        let show_time = view.active_sort_by != SortKey::Title && time.show;
        let meta_right = show_time.then_some(MetaText {
            text: time.label,
            color: if time.prominent {
                palette.ink.c950
            } else {
                palette.ink.c700
            },
            prominent: time.prominent,
        });
        let meta_left = if show_list {
            let right_extra = meta_right
                .as_ref()
                .map(|meta| approx_width(&meta.text, 11.0) + 8.0)
                .unwrap_or(0.0);
            let label = view
                .lists_by_id
                .get(task.list_id.as_str())
                .map(|list| list.name.clone())
                .unwrap_or_else(|| m.common.uncategorized.to_owned());
            Some(truncate_line(
                &label,
                (content_width - right_extra).max(1.0),
                11.0,
            ))
        } else {
            None
        };

        let desc_height = if description.is_empty() {
            0.0
        } else {
            DESC_TOP + description.len() as f32 * DESC_LINE_HEIGHT
        };
        let meta_height = if meta_left.is_some() || meta_right.is_some() {
            META_TOP + META_LINE_HEIGHT
        } else {
            0.0
        };
        let card_height = 2.0 * CARD_PAD_Y + TITLE_ROW_HEIGHT + desc_height + meta_height;

        Self {
            width,
            card_height,
            title,
            description,
            done: task.done,
            ring_color: priority_ring_color(task.priority, p),
            meta_left,
            meta_right,
            palette,
        }
    }

    fn canvas_width(&self) -> f32 {
        self.width + 2.0 * PREVIEW_MARGIN_X
    }

    fn canvas_height(&self) -> f32 {
        self.card_height + PREVIEW_MARGIN_TOP + PREVIEW_MARGIN_BOTTOM
    }
}

fn priority_ring_color(priority: TaskPriority, p: &Palette) -> Color {
    match priority {
        TaskPriority::P1 => p.p1,
        TaskPriority::P2 => p.p2,
        TaskPriority::P3 => p.p3,
        TaskPriority::P4 => p.ink.c500,
    }
}
