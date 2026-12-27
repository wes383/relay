//! Stage 3 workspace shell: sidebar, content card, and docked inspector.

use iced::alignment::{Horizontal, Vertical};
use iced::widget::{Row, Stack, column, container};
use iced::{Background, Border, Element, Length, Padding, Shadow};

use super::content::content_panel;
use super::inspector::{inspector_panel, task_sheet_layer};
use super::list_dialogs::{delete_list_dialog_layer, list_form_dialog_layer};
use super::mobile_nav::mobile_nav_layer;
use super::mobile_topbar::mobile_topbar;
use super::sidebar::{resize_handle_overlay, sidebar};
use super::task_dialogs::{delete_task_dialog_layer, task_form_dialog_layer};
use crate::app::{Message, RelayApp};
use crate::logic::layout::{self, LayoutTier};
use crate::logic::overlay::OverlayLayer;
use crate::logic::workspace_data::ViewMode;
use crate::logic::workspace_view::WorkspaceView;
use crate::strings::messages;
use crate::theme::{self, Palette, RADIUS_CARD};
use crate::ui::controls::{RevealAnchor, cursor_override, reveal_width};
use crate::ui::overlay::toast_layer;

pub fn view(app: &RelayApp) -> Element<'_, Message> {
    let p = theme::palette(app.is_dark());
    let tier = app.tier();
    let view = app.workspace_view();
    let mut columns: Vec<Element<'_, Message>> = Vec::new();
    if layout::sidebar_visible(tier) {
        columns.push(sidebar(app, &p));
    }
    columns.push(right_panel(app, &view, &p));

    let main: Element<'_, Message> = Row::with_children(columns)
        .width(Length::Fill)
        .height(Length::Fill)
        .into();
    let mut main_slot: Option<Element<'_, Message>> = Some(main);
    let mut layers: Vec<Element<'_, Message>> =
        Vec::with_capacity(OverlayLayer::BOTTOM_TO_TOP.len());
    for layer in OverlayLayer::BOTTOM_TO_TOP {
        if let Some(element) = shell_layer(app, layer, &view, &p, &mut main_slot) {
            layers.push(element);
        }
    }
    let stack: Element<'_, Message> = Stack::with_children(layers)
        .width(Length::Fill)
        .height(Length::Fill)
        .into();
    let drag_active = app.list_drag_active()
        || app.calendar_drag_active()
        || app.board_dragging_task_id().is_some();
    let interaction = if drag_active {
        Some(iced::mouse::Interaction::Pointer)
    } else {
        None
    };
    let content: Element<'_, Message> = cursor_override(stack, interaction);

    container(content)
        .width(Length::Fill)
        .height(Length::Fill)
        .style(move |_| container::Style {
            background: Some(Background::Color(p.canvas)),
            ..Default::default()
        })
        .into()
}

fn shell_layer<'a>(
    app: &'a RelayApp,
    layer: OverlayLayer,
    view: &WorkspaceView<'a>,
    p: &Palette,
    main_slot: &mut Option<Element<'a, Message>>,
) -> Option<Element<'a, Message>> {
    match layer {
        OverlayLayer::Base => main_slot.take(),
        OverlayLayer::ResizeHandles => resize_handle_overlay(app, p),
        OverlayLayer::TaskSheet => task_sheet_layer(app, view, p),
        OverlayLayer::MobileNav => mobile_nav_layer(app, p),
        OverlayLayer::ContextMenu => super::context_menu::context_menu_layer(app, p),
        OverlayLayer::ListFormDialog => list_form_dialog_layer(app, p),
        OverlayLayer::DeleteListDialog => delete_list_dialog_layer(app, p),
        OverlayLayer::TaskFormDialog => task_form_dialog_layer(app, p),
        OverlayLayer::DeleteTaskDialog => delete_task_dialog_layer(app, p),
        OverlayLayer::ImportDialog => super::transfer_dialog::import_dialog_layer(app, p),
        OverlayLayer::BatchDeleteDialog => super::batch_dialog::batch_delete_dialog_layer(app, p),
        OverlayLayer::CommandPalette => super::command_palette::command_palette_layer(app, p),
        OverlayLayer::QuickAdd => super::quick_add::quick_add_layer(app, p),
        OverlayLayer::CloseFailedDialog => super::storage_status::close_failed_layer(app, p),
        OverlayLayer::BoardDragPreview => super::board::drag_preview_layer(app, view, p),
        OverlayLayer::CalendarDragPreview => super::calendar::drag_preview_layer(app, view, p),
        OverlayLayer::Toast => {
            if app.toasts().is_empty() {
                None
            } else {
                Some(toast_layer(app.toasts(), p))
            }
        }
        OverlayLayer::ListMenu
        | OverlayLayer::ToolbarMenu
        | OverlayLayer::SettingsMenu
        | OverlayLayer::CalendarUnscheduled
        | OverlayLayer::CalendarDayPanel
        | OverlayLayer::SubtaskAdding
        | OverlayLayer::InspectorDraft
        | OverlayLayer::InspectorPopover
        | OverlayLayer::InspectorPicker
        | OverlayLayer::InspectorMenu
        | OverlayLayer::ActiveDrag => None,
    }
}

fn right_panel<'a>(
    app: &'a RelayApp,
    view: &WorkspaceView<'a>,
    p: &Palette,
) -> Element<'a, Message> {
    let pad = layout::outer_padding(app.window_width(), app.layout.sidebar_collapsed);
    let narrow = app.tier() == LayoutTier::Narrow;
    let body: Element<'a, Message> = if app.settings_open() {
        super::settings::settings_panel(app, p)
    } else {
        let mut sections: Vec<Element<'a, Message>> = Vec::new();
        if narrow {
            sections.push(mobile_topbar(app, view, p));
        }
        sections.push(content_panel(app, view, p));
        if layout::inspector_docked(app.tier())
            && (app.calendar_day_docked()
                || app.inspector_open()
                || app.inspector_closing()
                || app.inspector_panel_progress() > 0.0)
        {
            let show_calendar_day = app.calendar_day().is_some()
                || (app.selected_task().is_none() && app.calendar_day_panel_date().is_some());
            let panel = if show_calendar_day {
                super::calendar::calendar_day_panel(app, view, p)
            } else {
                inspector_panel(app, p)
            };
            sections.push(reveal_width(
                panel,
                0.0,
                f32::from(app.layout.inspector_width),
                app.inspector_panel_progress(),
                RevealAnchor::Right,
            ));
        }
        if narrow {
            column(sections)
                .width(Length::Fill)
                .height(Length::Fill)
                .into()
        } else {
            Row::with_children(sections)
                .width(Length::Fill)
                .height(Length::Fill)
                .into()
        }
    };
    let body = if let Some(banner) = super::storage_status::save_banner(app, p) {
        column![banner, body]
            .width(Length::Fill)
            .height(Length::Fill)
            .into()
    } else {
        body
    };
    let show_batch_bar = app.batch_selected_count() > 0
        && !app.settings_open()
        && view.effective_view_mode == ViewMode::List;
    let body: Element<'a, Message> = if show_batch_bar
        && let Some(bar) = super::batch_bar::batch_bar(app, messages(app.settings.locale), p)
    {
        let bar_layer = container(bar)
            .width(Length::Fill)
            .height(Length::Fill)
            .align_x(Horizontal::Center)
            .align_y(Vertical::Bottom)
            .padding(Padding {
                bottom: 20.0,
                ..Padding::ZERO
            });
        Stack::with_children(vec![body, bar_layer.into()])
            .width(Length::Fill)
            .height(Length::Fill)
            .into()
    } else {
        body
    };
    let chrome = layout::card_chrome(app.window_width());
    let palette = *p;
    let card = container(body)
        .width(Length::Fill)
        .height(Length::Fill)
        .clip(true)
        .style(move |_| container::Style {
            background: Some(Background::Color(palette.background)),
            border: if chrome {
                Border::default()
                    .color(palette.ink.c200)
                    .width(1.0)
                    .rounded(RADIUS_CARD)
            } else {
                Border::default()
            },
            shadow: if chrome {
                theme::shadow::card_chrome()
            } else {
                Shadow::default()
            },
            ..Default::default()
        });

    container(card)
        .width(Length::Fill)
        .height(Length::Fill)
        .padding(Padding {
            top: pad.top,
            bottom: pad.bottom,
            left: pad.left,
            right: pad.right,
        })
        .into()
}
