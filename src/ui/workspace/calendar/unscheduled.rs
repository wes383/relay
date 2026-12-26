//! Unscheduled tasks trigger and popover in the calendar header.

use iced::alignment::Vertical;
use iced::font::Weight;
use iced::widget::scrollable::Direction;
use iced::widget::{button as iced_button, column, container, row, scrollable, text};
use iced::{Background, Border, Color, Element, Length, Padding, Shadow};

use super::chip::task_chip;
use super::{CalendarContext, Message};

const POPUP_CHIP_HEIGHT: f32 = 26.0;
const POPUP_CHIP_GAP: f32 = 2.0;
use crate::app::CalendarHoverRegion;
use crate::logic::animation::{MENU_CLOSE_DURATION, MENU_DURATION};
use crate::logic::calendar::CalendarDropTarget;
use crate::logic::layout;
use crate::theme;
use crate::ui::controls::{hover_area, menu_scrollbar, scrollable_style};
use crate::ui::icons::{Icon, icon};
use crate::ui::overlay::{AnchorAlign, Anchored};

pub(super) fn control<'a>(ctx: &CalendarContext<'a>) -> Element<'a, Message> {
    let p = ctx.p;
    let m = ctx.m;
    let count = ctx.unscheduled_tasks().len();
    let drop_active = ctx.app.calendar_drop_target() == Some(&CalendarDropTarget::Unscheduled);
    let show_label = ctx.app.window_width() >= layout::CARD_MIN_WIDTH;
    let palette = p;
    let text_color = if drop_active { p.ink.c950 } else { p.ink.c700 };
    let mut content = row![icon(Icon::Inbox, 14.0, text_color)]
        .spacing(4.0)
        .align_y(Vertical::Center);
    if show_label {
        content = content.push(text(m.calendar.unscheduled).size(11.5).color(text_color));
    }
    content = content.push(text(count.to_string()).size(11.5).color(p.ink.c700));
    let trigger = iced_button(container(content).align_y(Vertical::Center))
        .height(Length::Fixed(28.0))
        .padding(Padding {
            top: 0.0,
            bottom: 0.0,
            left: 8.0,
            right: 8.0,
        })
        .on_press(Message::CalendarUnscheduledToggle)
        .style(move |_, status| {
            let hovered = matches!(
                status,
                iced_button::Status::Hovered | iced_button::Status::Pressed
            );
            let background = if drop_active {
                palette.ink.c200
            } else if hovered {
                palette.ink.c150
            } else {
                Color::TRANSPARENT
            };
            iced_button::Style {
                background: Some(Background::Color(background)),
                text_color: palette.ink.c950,
                border: Border::default().rounded(8.0),
                shadow: Shadow::default(),
                snap: true,
            }
        });
    let trigger: Element<'a, Message> = if ctx.app.calendar_drag_active() {
        hover_area(
            trigger,
            |point| Message::CalendarHover(CalendarHoverRegion::Unscheduled, point.y),
            Message::CalendarHoverExit(CalendarHoverRegion::Unscheduled),
        )
    } else {
        trigger.into()
    };
    let base_palette = ctx.p;
    let popup_ctx = ctx.with_palette(ctx.p);
    let open = ctx.app.calendar_unscheduled_open();
    Anchored::new(
        trigger,
        base_palette,
        move |popup_p: &theme::Palette| {
            let popup_ctx = popup_ctx.with_palette(*popup_p);
            popup(&popup_ctx)
        },
        open,
        Some(Message::CalendarUnscheduledClose),
    )
    .align(AnchorAlign::End)
    .gap(6.0)
    .duration(MENU_DURATION)
    .close_duration(MENU_CLOSE_DURATION)
    .into()
}

fn popup<'a>(ctx: &CalendarContext<'a>) -> Element<'a, Message> {
    let p = ctx.p;
    let m = ctx.m;
    let title = container(
        text(m.calendar.unscheduled_tasks)
            .size(10.5)
            .font(theme::font(Weight::Medium))
            .color(p.ink.c700),
    )
    .padding(Padding {
        top: 2.0,
        right: 12.0,
        bottom: 4.0,
        left: 12.0,
    });
    let tasks = ctx.unscheduled_tasks();
    let mut list = column![].spacing(POPUP_CHIP_GAP).width(Length::Fill);
    for task in tasks {
        list = list.push(task_chip(
            ctx,
            task,
            Length::Fill,
            Length::Fixed(POPUP_CHIP_HEIGHT),
        ));
    }
    let stride = POPUP_CHIP_HEIGHT + POPUP_CHIP_GAP;
    let content_height =
        (tasks.len() as f32 * stride - POPUP_CHIP_GAP).clamp(POPUP_CHIP_HEIGHT, 260.0);
    let inset_list = container(list)
        .padding(Padding {
            left: 6.0,
            right: 6.0,
            ..Padding::ZERO
        })
        .width(Length::Fill);
    let list_scroll = scrollable(inset_list)
        .direction(Direction::Vertical(menu_scrollbar()))
        .width(Length::Fill)
        .height(Length::Fixed(content_height))
        .style(scrollable_style(p));
    let palette = p;
    let style = move |_: &iced::Theme| -> container::Style {
        container::Style {
            background: Some(Background::Color(palette.background)),
            border: Border::default()
                .color(palette.ink.c200)
                .width(1.0)
                .rounded(12.0),
            shadow: theme::shadow::fade(theme::shadow::unscheduled_panel(), palette.fade),
            ..container::Style::default()
        }
    };
    container(column![title, list_scroll].width(Length::Fill))
        .width(Length::Fixed(280.0))
        .padding(Padding {
            top: 6.0,
            bottom: 6.0,
            left: 0.0,
            right: 0.0,
        })
        .style(style)
        .into()
}
