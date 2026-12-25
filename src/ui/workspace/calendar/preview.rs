//! Tilted canvas drag preview for calendar tasks.

use iced::advanced::text as iced_text;
use iced::border::Radius;
use iced::font::Weight;
use iced::widget::canvas::{self, Canvas, Frame, Geometry, Path, Stroke};
use iced::{Color, Element, Length, Point, Rectangle, Size, Theme, Vector};

use super::preview_draw::{draw_soft_shadow, draw_text};
use crate::app::{Message, RelayApp};
use crate::logic::calendar::{CalendarDropTarget, CalendarDropTime, preview_card_width};
use crate::logic::date_format::{DateMonthStyle, format_date_with_optional_year};
use crate::logic::time_format::format_time_value;
use crate::logic::titlebar::{workspace_layer_height, workspace_layer_point};
use crate::logic::workspace_data::{Task, TaskPriority};
use crate::logic::workspace_view::WorkspaceView;
use crate::strings::Messages;
use crate::theme::Palette;
use crate::ui::workspace::board_preview_text::{approx_width, flatten, truncate_line};

pub(super) const MARGIN_X: f32 = 32.0;
pub(super) const MARGIN_TOP: f32 = 16.0;
const MARGIN_BOTTOM: f32 = 46.0;
const CARD_PAD_X: f32 = 10.0;
pub(super) const CARD_HEIGHT: f32 = 55.0;
const TITLE_TOP: f32 = 8.0;
const META_TOP: f32 = 27.0;
const TILT_DEGREES: f32 = 1.5;

pub(super) fn drag_preview_layer<'a>(
    app: &'a RelayApp,
    view: &WorkspaceView<'_>,
    p: &Palette,
) -> Option<Element<'a, Message>> {
    let (task_id, cursor, offset, source_width) = app.calendar_drag_preview()?;
    let task: &Task = view
        .scope_tasks
        .iter()
        .copied()
        .find(|task| task.id == task_id)?;
    let m = crate::strings::messages(app.settings.locale);
    let card_width = preview_card_width(source_width);
    let preview = Preview::new(app, view, task, m, p, card_width);
    let (canvas_w, canvas_h) = (
        card_width + 2.0 * MARGIN_X,
        CARD_HEIGHT + MARGIN_TOP + MARGIN_BOTTOM,
    );
    // Pointer positions are window-space, while this layer starts below the
    // custom title bar; convert so the card stays anchored to the grab point.
    let (layer_x, layer_y) = workspace_layer_point(cursor.x, cursor.y);
    let origin = crate::logic::drag::clamp_preview_origin(
        crate::logic::drag::Point2::new(
            layer_x - offset.x - MARGIN_X,
            layer_y - offset.y - MARGIN_TOP,
        ),
        crate::logic::drag::Point2::new(canvas_w, canvas_h),
        crate::logic::drag::Point2::new(
            app.window_width(),
            workspace_layer_height(app.window_height()),
        ),
    );
    let (x, y) = (origin.x, origin.y);
    let canvas = Canvas::new(preview)
        .width(Length::Fixed(canvas_w))
        .height(Length::Fixed(canvas_h));
    let layer = iced::widget::container(
        iced::widget::column![
            iced::widget::space().height(Length::Fixed(y)),
            iced::widget::row![iced::widget::space().width(Length::Fixed(x)), canvas]
                .width(Length::Fill),
        ]
        .width(Length::Fill)
        .height(Length::Fill),
    )
    .width(Length::Fill)
    .height(Length::Fill)
    .align_x(iced::alignment::Horizontal::Left)
    .align_y(iced::alignment::Vertical::Top);
    Some(layer.into())
}

struct Preview {
    title: String,
    list_label: String,
    trailing: Option<(String, bool)>,
    background: Color,
    palette: Palette,
    width: f32,
}

impl Preview {
    fn new(
        app: &RelayApp,
        view: &WorkspaceView<'_>,
        task: &Task,
        m: &'static Messages,
        p: &Palette,
        width: f32,
    ) -> Self {
        let content_width = width - 2.0 * CARD_PAD_X;
        let title = truncate_line(&flatten(&task.title), content_width, 12.0);
        let list_label = view
            .lists_by_id
            .get(task.list_id.as_str())
            .map(|list| list.name.clone())
            .unwrap_or_else(|| m.common.uncategorized.to_owned());
        let target = app.calendar_drop_target();
        let (trailing_text, prominent) = target_preview_label(app, m, task, target);
        let right_extra = trailing_text
            .as_ref()
            .map(|label| approx_width(label, 10.5) + 8.0)
            .unwrap_or(0.0);
        let list_label = truncate_line(&list_label, (content_width - right_extra).max(1.0), 10.5);
        let background = if task.done || task.priority == TaskPriority::P4 {
            p.background
        } else {
            match task.priority {
                TaskPriority::P1 => p.p1_soft,
                TaskPriority::P2 => p.p2_soft,
                TaskPriority::P3 => p.p3_soft,
                TaskPriority::P4 => p.background,
            }
        };
        Self {
            title,
            list_label,
            trailing: trailing_text.map(|label| (label, prominent)),
            background,
            palette: *p,
            width,
        }
    }

    fn draw_shadow(&self, frame: &mut Frame) {
        let (ambient, contact) = if self.palette.dark {
            (0.36, 0.16)
        } else {
            (0.26, 0.10)
        };
        draw_soft_shadow(frame, self.width, 12.0, 16.0, 26.0, ambient, 36);
        draw_soft_shadow(frame, self.width, 4.0, 3.0, 6.0, contact, 16);
    }
}

fn target_preview_label(
    app: &RelayApp,
    m: &'static Messages,
    task: &Task,
    target: Option<&CalendarDropTarget>,
) -> (Option<String>, bool) {
    let locale = app.settings.locale;
    let date_order = app.settings.date_format;
    match target {
        Some(CalendarDropTarget::Date { date_key, time }) => {
            let date = format_date_with_optional_year(
                date_key,
                &app.today,
                locale,
                date_order,
                DateMonthStyle::Short,
            );
            let label = match time {
                CalendarDropTime::Keep => date,
                CalendarDropTime::AllDay => (m.calendar.all_day_date)(&date),
                CalendarDropTime::At(time) => format!(
                    "{date} {}",
                    format_time_value(Some(time.as_str()), locale, app.settings.time_format)
                ),
            };
            (Some(label), true)
        }
        Some(CalendarDropTarget::Unscheduled) => fallback_trailing(app, task),
        None => fallback_trailing(app, task),
    }
}

fn fallback_trailing(app: &RelayApp, task: &Task) -> (Option<String>, bool) {
    let locale = app.settings.locale;
    let date_order = app.settings.date_format;
    if let Some(time) = task.due_time.as_deref().filter(|value| !value.is_empty()) {
        return (
            Some(format_time_value(
                Some(time),
                locale,
                app.settings.time_format,
            )),
            false,
        );
    }
    task.due_date
        .as_deref()
        .filter(|value| !value.is_empty())
        .map(|date| {
            (
                Some(format_date_with_optional_year(
                    date,
                    &app.today,
                    locale,
                    date_order,
                    DateMonthStyle::Short,
                )),
                false,
            )
        })
        .unwrap_or((None, false))
}

impl canvas::Program<Message> for Preview {
    type State = ();

    fn draw(
        &self,
        _state: &(),
        renderer: &iced::Renderer,
        _theme: &Theme,
        bounds: Rectangle,
        _cursor: iced::mouse::Cursor,
    ) -> Vec<Geometry> {
        let mut frame = Frame::new(renderer, bounds.size());
        let origin = Point::new(MARGIN_X, MARGIN_TOP);
        let center = Point::new(origin.x + self.width / 2.0, origin.y + CARD_HEIGHT / 2.0);
        frame.with_save(|frame| {
            frame.translate(Vector::new(center.x, center.y));
            frame.rotate(TILT_DEGREES.to_radians());
            frame.translate(Vector::new(-center.x, -center.y));
            self.draw_shadow(frame);
            let card = Path::rounded_rectangle(
                Point::new(origin.x + 0.5, origin.y + 0.5),
                Size::new(self.width - 1.0, CARD_HEIGHT - 1.0),
                Radius::from(9.5),
            );
            frame.fill(&card, self.background);
            frame.stroke(
                &card,
                Stroke::default()
                    .with_color(self.palette.ink.c300)
                    .with_width(1.0),
            );
            let left = origin.x + CARD_PAD_X;
            draw_text(
                frame,
                &self.title,
                Point::new(left, origin.y + TITLE_TOP),
                12.0,
                1.35,
                Weight::Medium,
                self.palette.ink.c950,
                iced_text::Alignment::Left,
                self.width,
            );
            draw_text(
                frame,
                &self.list_label,
                Point::new(left, origin.y + META_TOP),
                10.5,
                1.3,
                Weight::Normal,
                self.palette.ink.c700,
                iced_text::Alignment::Left,
                self.width,
            );
            if let Some((label, prominent)) = &self.trailing {
                draw_text(
                    frame,
                    label,
                    Point::new(origin.x + self.width - CARD_PAD_X, origin.y + META_TOP),
                    10.5,
                    1.3,
                    if *prominent {
                        Weight::Medium
                    } else {
                        Weight::Normal
                    },
                    if *prominent {
                        self.palette.ink.c950
                    } else {
                        self.palette.ink.c700
                    },
                    iced_text::Alignment::Right,
                    self.width,
                );
            }
        });
        vec![frame.into_geometry()]
    }
}
