//! Toolbar fit heuristics: drop trigger labels, tab counts, then the left
//! filter before labels wrap or controls overflow.

use super::toolbar::toolbar_padding;
use crate::app::RelayApp;
use crate::logic::layout;
use crate::logic::workspace_data::{
    get_completed_sort_options, get_group_by_options, get_sort_options,
};
use crate::logic::workspace_view::{TaskTabView, WorkspaceView};
use crate::strings::Messages;

const TRIGGER_CHROME: f32 = 53.0;
const TRIGGER_ICON_ONLY: f32 = 29.0;
const CONTROL_GAP: f32 = 2.0;
const TOOLBAR_SAFETY_GAP: f32 = 10.0;
const VIEW_SWITCH_EXTRA: f32 = super::view_switch::VIEW_SWITCH_WIDTH + 9.0;

pub(super) fn shows_view_switch(app: &RelayApp, view: &WorkspaceView<'_>) -> bool {
    !view.list_only && app.window_width() >= layout::CARD_MIN_WIDTH
}

pub(super) struct ToolbarLabels {
    pub group: Option<&'static str>,
    pub sort: String,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(super) enum ToolbarFit {
    Labels,
    Icons,
    IconsWithoutCounts,
    LabelsWithoutLeft,
    IconsWithoutLeft,
}

impl ToolbarFit {
    pub(super) fn show_left(self) -> bool {
        !matches!(self, Self::LabelsWithoutLeft | Self::IconsWithoutLeft)
    }

    pub(super) fn show_tab_counts(self) -> bool {
        matches!(self, Self::Labels | Self::Icons)
    }

    pub(super) fn show_trigger_labels(self) -> bool {
        matches!(self, Self::Labels | Self::LabelsWithoutLeft)
    }
}

pub(super) fn toolbar_labels(
    app: &RelayApp,
    view: &WorkspaceView<'_>,
    m: &'static Messages,
) -> ToolbarLabels {
    let group = view.grouping_enabled.then(|| {
        get_group_by_options(app.settings.locale)
            .iter()
            .find(|option| option.id == view.effective_group_by)
            .map(|option| option.label)
            .unwrap_or(m.topbar.group_fallback)
    });
    let sort_options = if view.is_completed_view {
        get_completed_sort_options(app.settings.locale)
    } else {
        get_sort_options(app.settings.locale)
    };
    let sort = sort_options
        .iter()
        .find(|option| option.id == view.active_sort_by)
        .map(|option| option.label)
        .unwrap_or(m.topbar.sort_fallback)
        .to_owned();
    ToolbarLabels { group, sort }
}

fn approx_text_width(label: &str, font_size: f32) -> f32 {
    label
        .chars()
        .map(|ch| {
            if ch.is_ascii() {
                font_size * 0.62
            } else {
                font_size
            }
        })
        .sum()
}

fn toolbar_available_width(app: &RelayApp) -> f32 {
    let window_width = app.window_width();
    let panel_width = layout::content_panel_width(
        window_width,
        app.layout.sidebar_collapsed,
        app.layout.sidebar_width,
        app.inspector_open().then_some(app.layout.inspector_width),
    );
    let padding = toolbar_padding(window_width);
    (panel_width - padding.left - padding.right).max(0.0)
}

fn tabs_width(tabs: &[TaskTabView], wide: bool, show_counts: bool) -> f32 {
    let horizontal_padding = if wide { 28.0 } else { 24.0 };
    let label_size = if wide { 12.0 } else { 11.5 };
    let gap = if wide { 6.0 } else { 2.0 };
    let mut width = 0.0;
    for (index, tab) in tabs.iter().enumerate() {
        if index > 0 {
            width += gap;
        }
        width += horizontal_padding + approx_text_width(&tab.label, label_size);
        if show_counts {
            width += 6.0 + approx_text_width(&tab.count.to_string(), 9.5);
        }
    }
    width
}

fn left_widths(view: &WorkspaceView<'_>, wide: bool) -> (f32, Option<f32>) {
    match view.tabs.as_ref() {
        Some(tabs) => (
            tabs_width(tabs, wide, true),
            Some(tabs_width(tabs, wide, false)),
        ),
        None => (
            4.0 + approx_text_width(&view.view_label, 12.5)
                + 8.0
                + approx_text_width(&view.scope_tasks.len().to_string(), 10.5),
            None,
        ),
    }
}

fn controls_widths(
    view: &WorkspaceView<'_>,
    labels: &ToolbarLabels,
    m: &'static Messages,
) -> (f32, f32) {
    let mut icon_width = TRIGGER_ICON_ONLY;
    let mut label_width = TRIGGER_CHROME + approx_text_width(&labels.sort, 11.5);
    if view.grouping_enabled {
        icon_width += TRIGGER_ICON_ONLY + CONTROL_GAP;
        let group = labels.group.unwrap_or(m.topbar.group_fallback);
        label_width += CONTROL_GAP + TRIGGER_CHROME + approx_text_width(group, 11.5);
    }
    (icon_width, label_width)
}

fn choose_fit(
    available: f32,
    allow_labels_with_left: bool,
    left_with_counts: f32,
    left_without_counts: Option<f32>,
    icon_controls: f32,
    label_controls: f32,
) -> ToolbarFit {
    let fits = |width: f32| width + TOOLBAR_SAFETY_GAP <= available;
    if allow_labels_with_left && fits(left_with_counts + label_controls) {
        return ToolbarFit::Labels;
    }
    if fits(left_with_counts + icon_controls) {
        return ToolbarFit::Icons;
    }
    if let Some(left) = left_without_counts
        && fits(left + icon_controls)
    {
        return ToolbarFit::IconsWithoutCounts;
    }
    if fits(label_controls) {
        return ToolbarFit::LabelsWithoutLeft;
    }
    ToolbarFit::IconsWithoutLeft
}

pub(super) fn fit(
    app: &RelayApp,
    view: &WorkspaceView<'_>,
    labels: &ToolbarLabels,
    m: &'static Messages,
) -> ToolbarFit {
    let wide = app.window_width() >= layout::COMPACT_MIN_WIDTH;
    let (left_with_counts, left_without_counts) = left_widths(view, wide);
    let extra = if shows_view_switch(app, view) {
        VIEW_SWITCH_EXTRA
    } else {
        0.0
    };
    let available = toolbar_available_width(app);
    if app.window_width() < layout::COMPACT_MIN_WIDTH {
        let fits = |width: f32| width + extra + TOOLBAR_SAFETY_GAP <= available;
        return if fits(left_with_counts) {
            ToolbarFit::Labels
        } else {
            ToolbarFit::IconsWithoutCounts
        };
    }
    let (icon_controls, label_controls) = controls_widths(view, labels, m);
    choose_fit(
        available,
        app.window_width() >= layout::CARD_MIN_WIDTH,
        left_with_counts,
        left_without_counts,
        icon_controls + extra,
        label_controls + extra,
    )
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn prefers_labels_then_icons() {
        assert_eq!(
            choose_fit(400.0, true, 160.0, Some(120.0), 60.0, 200.0),
            ToolbarFit::Labels
        );
        assert_eq!(
            choose_fit(400.0, false, 160.0, Some(120.0), 60.0, 200.0),
            ToolbarFit::Icons
        );
        assert_eq!(
            choose_fit(300.0, true, 160.0, Some(120.0), 60.0, 200.0),
            ToolbarFit::Icons
        );
    }

    #[test]
    fn hides_tab_counts_before_removing_filter() {
        assert_eq!(
            choose_fit(200.0, true, 160.0, Some(120.0), 60.0, 200.0),
            ToolbarFit::IconsWithoutCounts
        );
    }

    #[test]
    fn removes_filter_and_restores_labels_when_icons_still_overflow() {
        assert_eq!(
            choose_fit(155.0, true, 120.0, Some(100.0), 60.0, 50.0),
            ToolbarFit::LabelsWithoutLeft
        );
        assert_eq!(
            choose_fit(55.0, true, 120.0, Some(100.0), 60.0, 50.0),
            ToolbarFit::IconsWithoutLeft
        );
    }

    #[test]
    fn title_has_no_tab_count_stage() {
        assert_eq!(
            choose_fit(55.0, true, 80.0, None, 60.0, 50.0),
            ToolbarFit::IconsWithoutLeft
        );
        assert_eq!(
            choose_fit(65.0, true, 80.0, None, 60.0, 50.0),
            ToolbarFit::LabelsWithoutLeft
        );
    }
}
