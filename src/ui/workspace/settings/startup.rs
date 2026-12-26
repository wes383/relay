use super::*;
use crate::logic::startup::{STARTUP_VIEW_OPTIONS, StartupView, VIEW_MODE_OPTIONS};
use crate::logic::workspace_data::ViewMode;
use crate::strings::SettingsMessages;

pub(in crate::ui::workspace::settings) fn startup_rows<'a>(
    app: &'a RelayApp,
    ms: &SettingsMessages,
    select_width: f32,
    row_padding_x: f32,
    p: &Palette,
) -> Vec<Element<'a, Message>> {
    let startup_options: Vec<SelectOption<'a, StartupView>> = STARTUP_VIEW_OPTIONS
        .iter()
        .map(|option| {
            let label = match option {
                StartupView::All => ms.open_on_launch_options.all,
                StartupView::Today => ms.open_on_launch_options.today,
                StartupView::LastVisited => ms.open_on_launch_options.last_visited,
                StartupView::List => ms.open_on_launch_options.list,
            };
            SelectOption::new(*option, label)
        })
        .collect();
    let startup_view = settings_select(
        app,
        SettingsMenu::StartupView,
        startup_options,
        &app.settings.startup_view,
        Message::SettingsSetStartupView,
        select_width,
        p,
    );

    let mut rows = vec![
        divider(p),
        setting_row(ms.open_on_launch, startup_view, row_padding_x, p),
    ];

    if app.settings.startup_view == StartupView::List {
        let selected_list = app.startup_list_selection().unwrap_or_default().to_owned();
        let list_options: Vec<SelectOption<'a, String>> = app
            .data
            .lists
            .iter()
            .map(|list| SelectOption::new(list.id.clone(), list.name.as_str()))
            .collect();
        let startup_list = settings_select(
            app,
            SettingsMenu::StartupList,
            list_options,
            &selected_list,
            Message::SettingsSetStartupList,
            select_width,
            p,
        );
        rows.push(divider(p));
        rows.push(setting_row(ms.startup_list, startup_list, row_padding_x, p));
    }

    let layout_options: Vec<SelectOption<'a, ViewMode>> = VIEW_MODE_OPTIONS
        .iter()
        .map(|option| {
            let label = match option {
                ViewMode::List => ms.default_layout_options.list,
                ViewMode::Board => ms.default_layout_options.board,
                ViewMode::Calendar => ms.default_layout_options.calendar,
            };
            SelectOption::new(*option, label)
        })
        .collect();
    let default_layout = settings_select(
        app,
        SettingsMenu::DefaultLayout,
        layout_options,
        &app.settings.default_view_mode,
        Message::SettingsSetDefaultViewMode,
        select_width,
        p,
    );
    rows.push(divider(p));
    rows.push(setting_row(
        ms.default_layout,
        default_layout,
        row_padding_x,
        p,
    ));
    rows
}
