//! Localized option lists and navigation metadata for the workspace.

use crate::logic::i18n::Locale;

use super::types::{
    GroupBy, NavIconKey, NavId, NavItemMeta, PersonMeta, PersonTone, SortKey, TaskPriority,
};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct PriorityOption {
    pub id: TaskPriority,
    pub label: &'static str,
    pub description: &'static str,
}

pub fn get_priority_options(locale: Locale) -> Vec<PriorityOption> {
    let descriptions: [&'static str; 4] = match locale {
        Locale::Zh => ["最高", "高", "中", "低"],
        Locale::En => ["Highest", "High", "Medium", "Low"],
    };
    [
        TaskPriority::P1,
        TaskPriority::P2,
        TaskPriority::P3,
        TaskPriority::P4,
    ]
    .into_iter()
    .zip(descriptions)
    .map(|(id, description)| PriorityOption {
        id,
        label: id.label(),
        description,
    })
    .collect()
}

pub fn get_priority_option(priority: TaskPriority, locale: Locale) -> PriorityOption {
    get_priority_options(locale)
        .into_iter()
        .find(|option| option.id == priority)
        .expect("priority option exists")
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct GroupByOption {
    pub id: GroupBy,
    pub label: &'static str,
}

pub fn get_group_by_options(locale: Locale) -> Vec<GroupByOption> {
    let labels: [&'static str; 4] = match locale {
        Locale::Zh => ["按时间", "按优先级", "按清单", "不分组"],
        Locale::En => ["By date", "By priority", "By list", "No grouping"],
    };
    [
        GroupBy::Time,
        GroupBy::Priority,
        GroupBy::List,
        GroupBy::None,
    ]
    .into_iter()
    .zip(labels)
    .map(|(id, label)| GroupByOption { id, label })
    .collect()
}

pub fn nav_label(id: NavId, locale: Locale) -> &'static str {
    match (id, locale) {
        (NavId::Today, Locale::Zh) => "今天",
        (NavId::MyTasks, Locale::Zh) => "全部",
        (NavId::Completed, Locale::Zh) => "已完成",
        (NavId::Today, Locale::En) => "Today",
        (NavId::MyTasks, Locale::En) => "All",
        (NavId::Completed, Locale::En) => "Completed",
    }
}

pub fn get_workspace_nav(locale: Locale) -> Vec<NavItemMeta> {
    [
        (NavId::Today, NavIconKey::Today),
        (NavId::MyTasks, NavIconKey::Tasks),
        (NavId::Completed, NavIconKey::Completed),
    ]
    .into_iter()
    .map(|(id, icon)| NavItemMeta {
        id,
        label: nav_label(id, locale),
        icon,
    })
    .collect()
}

pub const PEOPLE: [PersonMeta; 1] = [PersonMeta {
    id: "lin",
    name: "林深",
    initial: "林",
    tone: PersonTone::Ink,
}];

pub fn get_person(id: &str) -> Option<PersonMeta> {
    PEOPLE.iter().copied().find(|person| person.id == id)
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct SortOption {
    pub id: SortKey,
    pub label: &'static str,
}

pub fn get_sort_options(locale: Locale) -> Vec<SortOption> {
    let labels: [&'static str; 4] = match locale {
        Locale::Zh => ["到期时间", "创建时间", "标题", "完成时间"],
        Locale::En => ["Due date", "Created", "Title", "Completed"],
    };
    [
        (SortKey::Due, labels[0]),
        (SortKey::Created, labels[1]),
        (SortKey::Title, labels[2]),
    ]
    .into_iter()
    .map(|(id, label)| SortOption { id, label })
    .collect()
}

pub fn get_completed_sort_options(locale: Locale) -> Vec<SortOption> {
    let labels: [&'static str; 4] = match locale {
        Locale::Zh => ["到期时间", "创建时间", "标题", "完成时间"],
        Locale::En => ["Due date", "Created", "Title", "Completed"],
    };
    [
        (SortKey::Completed, labels[3]),
        (SortKey::Due, labels[0]),
        (SortKey::Created, labels[1]),
        (SortKey::Title, labels[2]),
    ]
    .into_iter()
    .map(|(id, label)| SortOption { id, label })
    .collect()
}
