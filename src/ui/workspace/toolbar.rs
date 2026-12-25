//! List view toolbar: filter tabs plus grouping and sorting dropdowns.

use iced::alignment::Vertical;
use iced::font::Weight;
use iced::widget::{button as iced_button, container, row, space, text};
use iced::{Background, Border, Element, Length, Padding};

use super::toolbar_fit::shows_view_switch;
use super::toolbar_trigger::trigger_button;
use super::view_switch::view_mode_switch;
use crate::app::{Message, RelayApp, ToolbarMenu};
use crate::logic::layout;
use crate::logic::workspace_view::{TaskTabView, WorkspaceView};
use crate::strings::{Messages, messages};
use crate::theme::{self, Palette};
use crate::ui::icons::Icon;
use crate::ui::overlay::{AnchorAlign, MenuEntry, dropdown_menu_with_width};

const MENU_WIDTH: f32 = 136.0;

pub(super) fn toolbar_padding(window_width: f32) -> Padding {
    if window_width >= layout::COMPACT_MIN_WIDTH {
        Padding {
            top: 10.0,
            right: 10.0,
            bottom: 8.0,
            left: 10.0,
        }
    } else if window_width >= layout::CARD_MIN_WIDTH {
        Padding {
            top: 16.0,
            right: 16.0,
            bottom: 8.0,
            left: 16.0,
        }
    } else {
        Padding {
            top: 16.0,
            right: 12.0,
            bottom: 8.0,
            left: 12.0,
        }
    }
}

pub(super) fn view_toolbar<'a>(
    app: &'a RelayApp,
    view: &WorkspaceView<'_>,
    p: &Palette,
) -> Element<'a, Message> {
    let m = messages(app.settings.locale);
    let labels = super::toolbar_fit::toolbar_labels(app, view, m);
    let fit = super::toolbar_fit::fit(app, view, &labels, m);
    let wide = app.window_width() >= layout::COMPACT_MIN_WIDTH;
    let left: Element<'a, Message> = if !fit.show_left() {
        space().width(Length::Fixed(0.0)).into()
    } else if let Some(tabs) = view.tabs.as_ref() {
        tabs_row(tabs, wide, fit.show_tab_counts(), p)
    } else {
        title_label(view.view_label.clone(), view.scope_tasks.len(), p)
    };
    let controls = right_controls(app, view, &labels, fit.show_trigger_labels(), m, p);
    container(
        row![left, space().width(Length::Fill), controls]
            .align_y(Vertical::Center)
            .width(Length::Fill),
    )
    .width(Length::Fill)
    .padding(toolbar_padding(app.window_width()))
    .into()
}

fn tabs_row<'a>(
    tabs: &[TaskTabView],
    wide: bool,
    show_counts: bool,
    p: &Palette,
) -> Element<'a, Message> {
    let palette = *p;
    let mut buttons: Vec<Element<'a, Message>> = Vec::with_capacity(tabs.len());
    for tab in tabs {
        let active = tab.active;
        let mut parts: Vec<Element<'a, Message>> = vec![
            text(tab.label.clone())
                .size(if wide { 12.0 } else { 11.5 })
                .font(theme::font(if active {
                    Weight::Medium
                } else {
                    Weight::Normal
                }))
                .color(if active {
                    palette.ink.c950
                } else {
                    palette.ink.c750
                })
                .wrapping(iced::widget::text::Wrapping::None)
                .into(),
        ];
        if show_counts {
            parts.push(
                text(tab.count.to_string())
                    .size(9.5)
                    .font(theme::font(Weight::Normal))
                    .color(if active {
                        palette.ink.c800
                    } else {
                        palette.ink.c700
                    })
                    .into(),
            );
        }
        let content =
            container(row(parts).spacing(6.0).align_y(Vertical::Center)).center_y(Length::Fill);
        buttons.push(
            iced_button(content)
                .height(Length::Fixed(28.0))
                .padding(Padding {
                    top: 0.0,
                    bottom: 0.0,
                    left: if wide { 14.0 } else { 12.0 },
                    right: if wide { 14.0 } else { 12.0 },
                })
                .on_press(Message::SelectTab(tab.id))
                .style(move |_, status| {
                    let hovered = matches!(
                        status,
                        iced::widget::button::Status::Hovered
                            | iced::widget::button::Status::Pressed
                    );
                    let background = if active {
                        palette.ink.c200
                    } else if hovered {
                        palette.ink.c150
                    } else {
                        iced::Color::TRANSPARENT
                    };
                    iced::widget::button::Style {
                        background: Some(Background::Color(background)),
                        text_color: palette.ink.c950,
                        border: Border::default().rounded(theme::RADIUS_PILL),
                        shadow: iced::Shadow::default(),
                        snap: true,
                    }
                })
                .into(),
        );
    }
    row![container(row(buttons).spacing(if wide { 6.0 } else { 2.0 })).clip(true)]
        .width(Length::Shrink)
        .into()
}

fn title_label<'a>(label: String, count: usize, p: &Palette) -> Element<'a, Message> {
    container(
        row![
            text(label)
                .size(12.5)
                .font(theme::font(Weight::Medium))
                .color(p.ink.c900)
                .wrapping(iced::widget::text::Wrapping::None),
            text(count.to_string())
                .size(10.5)
                .font(theme::font(Weight::Normal))
                .color(p.ink.c700),
        ]
        .spacing(8.0)
        .align_y(Vertical::Center),
    )
    .padding(Padding {
        left: 4.0,
        ..Padding::ZERO
    })
    .into()
}

fn right_controls<'a>(
    app: &'a RelayApp,
    view: &WorkspaceView<'_>,
    labels: &super::toolbar_fit::ToolbarLabels,
    show_labels: bool,
    m: &'static Messages,
    p: &Palette,
) -> Element<'a, Message> {
    let palette = *p;
    // Popup rows/panel fade with the anchored menu transition; triggers stay solid.
    let menu_p = theme::faded(p, app.anchored_menu_fade());
    let mut controls: Vec<Element<'a, Message>> = Vec::new();
    let show_inline_controls = app.window_width() >= layout::COMPACT_MIN_WIDTH;
    if show_inline_controls && view.grouping_enabled {
        let group_label = labels.group.unwrap_or(m.topbar.group_fallback);
        let mut entries = vec![MenuEntry::Label(m.task_list.group_by_label)];
        entries.extend(app.toolbar_menu_entries(ToolbarMenu::Group));
        let trigger = trigger_button(
            Icon::Layers,
            ToolbarMenu::Group,
            group_label.to_owned(),
            show_labels,
            p,
        );
        controls.push(dropdown_menu_with_width(
            trigger,
            app.toolbar_menu() == Some(ToolbarMenu::Group),
            entries,
            Message::CloseToolbarMenu,
            AnchorAlign::End,
            MENU_WIDTH,
            &menu_p,
        ));
    }
    if show_inline_controls {
        let mut sort_entries = vec![MenuEntry::Label(m.task_list.sort_by_label)];
        sort_entries.extend(app.toolbar_menu_entries(ToolbarMenu::Sort));
        let sort_trigger = trigger_button(
            Icon::ArrowUpDown,
            ToolbarMenu::Sort,
            labels.sort.clone(),
            show_labels,
            p,
        );
        controls.push(dropdown_menu_with_width(
            sort_trigger,
            app.toolbar_menu() == Some(ToolbarMenu::Sort),
            sort_entries,
            Message::CloseToolbarMenu,
            AnchorAlign::End,
            MENU_WIDTH,
            &menu_p,
        ));
    }

    if shows_view_switch(app, view) {
        let separator = container(
            container(space())
                .width(Length::Fixed(1.0))
                .height(Length::Fixed(14.0))
                .style(move |_| container::Style {
                    background: Some(Background::Color(palette.ink.c250)),
                    ..Default::default()
                }),
        )
        .padding(Padding {
            left: 2.0,
            right: 2.0,
            ..Padding::ZERO
        });
        controls.push(separator.into());
        controls.push(view_mode_switch(app, view, m, p));
    }
    row(controls).spacing(2.0).align_y(Vertical::Center).into()
}
