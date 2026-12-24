//! Board card drag state machine: 5 px threshold, column targeting, and drop toast.

use iced::Point;

use super::RelayApp;
use crate::logic::drag::{Point2, exceeds_drag_threshold};
use crate::logic::task_mutations::apply_task_group_drop_in_place;
use crate::logic::workspace_data::ViewMode;

#[derive(Debug, Clone)]
pub(super) struct BoardDrag {
    pub(super) task_id: String,
    source_group_id: String,
    start_cursor: Point,
    pub(super) cursor: Point,
    pub(super) offset: Point,
    pub(super) dragging: bool,
    pub(super) hover_group_id: Option<String>,
}

impl RelayApp {
    pub(super) fn begin_board_drag(&mut self, task_id: &str, cursor: Point, local: Point) {
        if self.any_drag_session_active() {
            return;
        }
        let source_group_id = {
            let view = self.workspace_view();
            if view.effective_view_mode != ViewMode::Board {
                return;
            }
            let Some(source) = view
                .groups
                .iter()
                .find(|group| group.tasks.iter().any(|task| task.id == task_id))
            else {
                return;
            };
            source.id.clone()
        };
        self.toolbar_menu = None;
        self.list_menu_open = None;
        self.board_drag = Some(BoardDrag {
            task_id: task_id.to_owned(),
            source_group_id,
            start_cursor: cursor,
            cursor,
            offset: local,
            dragging: false,
            hover_group_id: None,
        });
    }

    pub(super) fn update_board_drag(&mut self, position: Point) {
        let Some(drag) = self.board_drag.as_mut() else {
            return;
        };
        drag.cursor = position;
        if !drag.dragging
            && exceeds_drag_threshold(
                Point2::new(drag.start_cursor.x, drag.start_cursor.y),
                Point2::new(position.x, position.y),
            )
        {
            drag.dragging = true;
        }
    }

    pub(super) fn board_group_enter(&mut self, group_id: &str) {
        let Some(drag) = self.board_drag.as_ref() else {
            return;
        };
        let view = self.workspace_view();
        let Some(source) = view
            .groups
            .iter()
            .find(|group| group.id == drag.source_group_id)
        else {
            return;
        };
        let Some(task) = source.tasks.iter().find(|task| task.id == drag.task_id) else {
            return;
        };
        let valid = view.groups.iter().any(|group| {
            group.id == group_id
                && group.id != drag.source_group_id
                && group.drop_update.is_some()
                && group.accepts_drop(task)
        });
        if let Some(drag) = self.board_drag.as_mut() {
            drag.hover_group_id = valid.then(|| group_id.to_owned());
        }
    }

    pub(super) fn board_group_exit(&mut self, group_id: &str) {
        if let Some(drag) = self.board_drag.as_mut()
            && drag.hover_group_id.as_deref() == Some(group_id)
        {
            drag.hover_group_id = None;
        }
    }

    pub(super) fn finish_board_drag(&mut self) {
        let Some(drag) = self.board_drag.take() else {
            return;
        };
        if !drag.dragging {
            self.select_task(&drag.task_id);
            return;
        }
        let Some(group_id) = drag.hover_group_id else {
            return;
        };
        let target = {
            let view = self.workspace_view();
            view.groups
                .iter()
                .find(|group| group.id == group_id)
                .and_then(|group| {
                    group
                        .drop_update
                        .clone()
                        .map(|update| (update, group.label.clone()))
                })
        };
        let Some((update, label)) = target else {
            return;
        };
        let Some(outcome) = apply_task_group_drop_in_place(&mut self.data, &drag.task_id, &update)
        else {
            return;
        };
        self.mark_dirty();
        self.push_group_drop_toast(outcome, &label);
    }

    pub(super) fn cancel_board_drag(&mut self) {
        self.board_drag = None;
    }
}
