use crate::logic::i18n::Locale;
use crate::logic::workspace_data::{
    GroupBy, NavId, SortKey, TabId, ViewMode, create_initial_data, localize_seed_data,
};
use crate::logic::workspace_view::{WorkspaceViewInput, derive_workspace_view};

// describe("双语种子数据与视图")
// web test: "createInitialData 按语言生成种子内容"
#[test]
fn create_initial_data_uses_locale_specific_seed_content() {
    let today = "2026-12-22";
    let zh = create_initial_data(today, Locale::Zh);
    let en = create_initial_data(today, Locale::En);
    assert_eq!(zh.lists[0].name, "学习");
    assert_eq!(en.lists[0].name, "Study");
    assert_ne!(zh.tasks[0].title, en.tasks[0].title);
    assert_eq!(zh.tasks.len(), en.tasks.len());
    let zh_ids: Vec<&str> = zh.tasks.iter().map(|task| task.id.as_str()).collect();
    let en_ids: Vec<&str> = en.tasks.iter().map(|task| task.id.as_str()).collect();
    assert_eq!(zh_ids, en_ids);
}

// web test: "localizeSeedData 只翻译未改动的种子内容"
#[test]
fn localize_seed_data_only_translates_untouched_seed_content() {
    let today = "2026-12-22";
    let zh = create_initial_data(today, Locale::Zh);
    assert_eq!(localize_seed_data(&zh, Locale::Zh, Locale::Zh), zh);

    let en = localize_seed_data(&zh, Locale::Zh, Locale::En);
    let expected = create_initial_data(today, Locale::En);
    let list_names: Vec<&str> = en.lists.iter().map(|list| list.name.as_str()).collect();
    let expected_list_names: Vec<&str> = expected
        .lists
        .iter()
        .map(|list| list.name.as_str())
        .collect();
    assert_eq!(list_names, expected_list_names);
    let task_titles: Vec<&str> = en.tasks.iter().map(|task| task.title.as_str()).collect();
    let expected_titles: Vec<&str> = expected
        .tasks
        .iter()
        .map(|task| task.title.as_str())
        .collect();
    assert_eq!(task_titles, expected_titles);
    let subtask_titles: Vec<&str> = en.tasks[0]
        .subtasks
        .iter()
        .map(|subtask| subtask.title.as_str())
        .collect();
    let expected_subtask_titles: Vec<&str> = expected.tasks[0]
        .subtasks
        .iter()
        .map(|subtask| subtask.title.as_str())
        .collect();
    assert_eq!(subtask_titles, expected_subtask_titles);

    let mut edited = zh.clone();
    for list in &mut edited.lists {
        if list.id == "study" {
            list.name = "我的学习".to_string();
        }
    }
    let first_id = zh.tasks[0].id.clone();
    for task in &mut edited.tasks {
        if task.id == first_id {
            task.title = "自定义标题".to_string();
        }
    }
    let translated = localize_seed_data(&edited, Locale::Zh, Locale::En);
    assert_eq!(
        translated
            .lists
            .iter()
            .find(|list| list.id == "study")
            .unwrap()
            .name,
        "我的学习"
    );
    assert_eq!(
        translated
            .lists
            .iter()
            .find(|list| list.id == "life")
            .unwrap()
            .name,
        "Life"
    );
    assert_eq!(translated.tasks[0].title, "自定义标题");
    assert_eq!(translated.tasks[1].title, expected.tasks[1].title);
}

// web test: "deriveWorkspaceView 支持英文标签与分组"
#[test]
fn derive_workspace_view_supports_english_labels_and_groups() {
    let today = "2026-12-22";
    let data = create_initial_data(today, Locale::En);
    let view = derive_workspace_view(&WorkspaceViewInput {
        data: &data,
        active_nav: NavId::Today,
        active_list_id: None,
        active_tab: TabId::All,
        sort_by: SortKey::Due,
        group_by: GroupBy::Time,
        completed_sort_by: SortKey::Completed,
        view_mode: ViewMode::List,
        today,
        locale: Locale::En,
        date_order: None,
    });
    assert_eq!(view.view_label, "Today");
    assert_eq!(view.groups[0].label, "Tue, Dec 22");
    let grouped = &view.groups[0].tasks[0];
    let source_title = data
        .tasks
        .iter()
        .find(|task| task.id == grouped.id)
        .unwrap()
        .title
        .as_str();
    assert_eq!(grouped.title, source_title);
    assert!(grouped.title.chars().next().unwrap().is_ascii_alphabetic());
}
