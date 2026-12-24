//! Calendar workspace body: shared context plus header and active view.

use std::collections::HashMap;

use iced::widget::{column, container, space};
use iced::{Background, Element, Length};

use crate::app::{Message, RelayApp};
use crate::logic::calendar::CalendarMode;
use crate::logic::workspace_data::Task;
use crate::logic::workspace_view::WorkspaceView;
use crate::strings::Messages;
use crate::theme::Palette;

mod chip;
mod chrome;
mod day_panel;
mod day_panel_row;
mod month;
mod preview;
mod preview_draw;
mod style;
mod timeline;
mod timeline_all_day;
mod timeline_axis;
mod timeline_header;
mod unscheduled;

pub(crate) use day_panel::calendar_day_panel;

pub(super) fn drag_preview_layer<'a>(
    app: &'a RelayApp,
    view: &WorkspaceView<'_>,
    p: &Palette,
) -> Option<Element<'a, Message>> {
    preview::drag_preview_layer(app, view, p)
}

pub struct CalendarContext<'a> {
    pub app: &'a RelayApp,
    pub view: WorkspaceView<'a>,
    pub m: &'static Messages,
    pub p: Palette,
    pub day_only: bool,
    pub mode: CalendarMode,
    pub anchor: String,
    tasks_by_date: HashMap<String, Vec<usize>>,
    unscheduled: Vec<usize>,
}

impl<'a> CalendarContext<'a> {
    fn new(app: &'a RelayApp, view: &WorkspaceView<'a>, m: &'static Messages, p: &Palette) -> Self {
        let day_only = view.is_today_view;
        let mode = app.active_calendar_mode(day_only);
        let anchor = app.effective_calendar_anchor(day_only).to_owned();
        let view = view.clone();
        let mut tasks_by_date: HashMap<String, Vec<usize>> = HashMap::new();
        let mut unscheduled = Vec::new();
        for (index, task) in view.scope_tasks.iter().enumerate() {
            match task.due_date.as_deref() {
                Some(date) if !date.is_empty() => {
                    tasks_by_date
                        .entry(date.to_owned())
                        .or_default()
                        .push(index);
                }
                _ => unscheduled.push(index),
            }
        }
        let tasks = &view.scope_tasks;
        for bucket in tasks_by_date.values_mut() {
            bucket.sort_by(|&a, &b| compare_calendar_tasks(tasks[a], tasks[b]));
        }
        Self {
            app,
            view,
            m,
            p: *p,
            day_only,
            mode,
            anchor,
            tasks_by_date,
            unscheduled,
        }
    }

    pub fn tasks(&self, date_key: &str) -> Vec<&Task> {
        self.tasks_by_date
            .get(date_key)
            .map(|indices| {
                indices
                    .iter()
                    .map(|&index| self.view.scope_tasks[index])
                    .collect()
            })
            .unwrap_or_default()
    }

    pub fn unscheduled_tasks(&self) -> Vec<&Task> {
        self.unscheduled
            .iter()
            .map(|&index| self.view.scope_tasks[index])
            .collect()
    }

    pub fn is_today(&self, date_key: &str) -> bool {
        date_key == self.app.today
    }

    pub fn is_selected(&self, task: &Task) -> bool {
        self.app.selected_task_id() == Some(task.id.as_str())
    }

    pub fn is_dragging(&self, task: &Task) -> bool {
        self.app.calendar_dragging_task_id() == Some(task.id.as_str())
    }

    pub fn is_hovered_task(&self, task: &Task) -> bool {
        self.app.calendar_hovered_task() == Some(task.id.as_str())
            && self.app.selected_task_id() != Some(task.id.as_str())
    }
}

fn compare_calendar_tasks(a: &Task, b: &Task) -> std::cmp::Ordering {
    let a_time = a.due_time.as_deref().unwrap_or("");
    let b_time = b.due_time.as_deref().unwrap_or("");
    a_time
        .cmp(b_time)
        .then_with(|| a.title.to_lowercase().cmp(&b.title.to_lowercase()))
}

pub(super) fn calendar_body<'a>(
    app: &'a RelayApp,
    view: &WorkspaceView<'a>,
    m: &'static Messages,
    p: &Palette,
) -> Element<'a, Message> {
    let ctx = CalendarContext::new(app, view, m, p);
    let body: Element<'a, Message> = match ctx.mode {
        CalendarMode::Month => month::month_view(&ctx),
        CalendarMode::Week | CalendarMode::Day => timeline::timeline_view(&ctx),
    };
    column![chrome::header(&ctx), body]
        .width(Length::Fill)
        .height(Length::Fill)
        .into()
}

pub(super) fn drag_preview_offset(local: iced::Point) -> iced::Point {
    let x = local.x.clamp(16.0, (preview::CARD_WIDTH - 24.0).max(16.0));
    let y = local.y.clamp(12.0, (preview::CARD_HEIGHT - 18.0).max(12.0));
    iced::Point::new(x, y)
}

pub(super) fn calendar_divider<'a>(p: &Palette) -> Element<'a, Message> {
    let palette = *p;
    container(space())
        .width(Length::Fixed(1.0))
        .height(Length::Fill)
        .style(move |_| container::Style {
            background: Some(Background::Color(palette.line_subtle)),
            ..container::Style::default()
        })
        .into()
}

pub(super) fn line_divider<'a>(p: &Palette) -> Element<'a, Message> {
    let palette = *p;
    container(space())
        .width(Length::Fill)
        .height(Length::Fixed(1.0))
        .style(move |_| container::Style {
            background: Some(Background::Color(palette.line_subtle)),
            ..container::Style::default()
        })
        .into()
}
