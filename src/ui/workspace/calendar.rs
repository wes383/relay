//! Calendar workspace body: shared context plus header and active view.

use std::collections::HashMap;
use std::rc::Rc;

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

pub(crate) use day_panel::{calendar_day_panel, calendar_day_panel_content};

pub(super) fn drag_preview_layer<'a>(
    app: &'a RelayApp,
    view: &WorkspaceView<'_>,
    p: &Palette,
) -> Option<Element<'a, Message>> {
    preview::drag_preview_layer(app, view, p)
}

#[derive(Clone)]
pub struct CalendarContext<'a> {
    pub app: &'a RelayApp,
    pub m: &'static Messages,
    pub p: Palette,
    pub day_only: bool,
    pub mode: CalendarMode,
    pub anchor: Rc<str>,
    tasks_by_date: Rc<HashMap<&'a str, Vec<&'a Task>>>,
    unscheduled: Rc<Vec<&'a Task>>,
}

impl<'a> CalendarContext<'a> {
    fn new(app: &'a RelayApp, view: &WorkspaceView<'a>, m: &'static Messages, p: &Palette) -> Self {
        let day_only = view.is_today_view;
        let mode = app.active_calendar_mode(day_only);
        let anchor = app.effective_calendar_anchor(day_only).to_owned();
        let anchor = Rc::from(anchor.as_str());
        let mut tasks_by_date: HashMap<&'a str, Vec<&'a Task>> = HashMap::new();
        let mut unscheduled = Vec::new();
        for task in view.scope_tasks.iter().copied() {
            match task.due_date.as_deref() {
                Some(date) if !date.is_empty() => {
                    tasks_by_date.entry(date).or_default().push(task);
                }
                _ => unscheduled.push(task),
            }
        }
        for bucket in tasks_by_date.values_mut() {
            crate::logic::calendar::sort_calendar_tasks(bucket);
        }
        Self {
            app,
            m,
            p: *p,
            day_only,
            mode,
            anchor,
            tasks_by_date: Rc::new(tasks_by_date),
            unscheduled: Rc::new(unscheduled),
        }
    }

    pub(super) fn with_palette(&self, p: Palette) -> Self {
        Self {
            app: self.app,
            m: self.m,
            p,
            day_only: self.day_only,
            mode: self.mode,
            anchor: Rc::clone(&self.anchor),
            tasks_by_date: Rc::clone(&self.tasks_by_date),
            unscheduled: Rc::clone(&self.unscheduled),
        }
    }

    pub fn tasks(&self, date_key: &str) -> &[&'a Task] {
        self.tasks_by_date
            .get(date_key)
            .map(Vec::as_slice)
            .unwrap_or(&[])
    }

    pub fn unscheduled_tasks(&self) -> &[&'a Task] {
        self.unscheduled.as_slice()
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
    column![chrome::header(&ctx, view), body]
        .width(Length::Fill)
        .height(Length::Fill)
        .into()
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
