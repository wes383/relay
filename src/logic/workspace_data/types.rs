//! Workspace data types shared across the desktop UI and logic layers.

use serde::{Deserialize, Serialize};

use crate::logic::recurrence::RecurrenceRule;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum TaskStatus {
    Open,
    Done,
}

impl TaskStatus {
    pub const fn as_str(self) -> &'static str {
        match self {
            Self::Open => "open",
            Self::Done => "done",
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Hash, Serialize, Deserialize)]
#[serde(rename_all = "kebab-case")]
pub enum ListIconKey {
    Book,
    Coffee,
    Heart,
    Briefcase,
    Bulb,
    #[default]
    Folder,
    Home,
    Plane,
    ShoppingCart,
    Utensils,
    Dumbbell,
    GraduationCap,
    Code,
    Music,
    Gamepad,
    Camera,
    Wallet,
    Gift,
    Palette,
    Paw,
    Star,
    Flag,
    Calendar,
    Clock,
    Bookmark,
    Tag,
    Sprout,
    ChefHat,
    Film,
    Car,
}

impl ListIconKey {
    pub const fn as_str(self) -> &'static str {
        match self {
            Self::Book => "book",
            Self::Coffee => "coffee",
            Self::Heart => "heart",
            Self::Briefcase => "briefcase",
            Self::Bulb => "bulb",
            Self::Folder => "folder",
            Self::Home => "home",
            Self::Plane => "plane",
            Self::ShoppingCart => "shopping-cart",
            Self::Utensils => "utensils",
            Self::Dumbbell => "dumbbell",
            Self::GraduationCap => "graduation-cap",
            Self::Code => "code",
            Self::Music => "music",
            Self::Gamepad => "gamepad",
            Self::Camera => "camera",
            Self::Wallet => "wallet",
            Self::Gift => "gift",
            Self::Palette => "palette",
            Self::Paw => "paw",
            Self::Star => "star",
            Self::Flag => "flag",
            Self::Calendar => "calendar",
            Self::Clock => "clock",
            Self::Bookmark => "bookmark",
            Self::Tag => "tag",
            Self::Sprout => "sprout",
            Self::ChefHat => "chef-hat",
            Self::Film => "film",
            Self::Car => "car",
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Serialize, Deserialize)]
#[serde(rename_all = "kebab-case")]
pub enum NavId {
    #[default]
    MyTasks,
    Today,
    Completed,
}

impl NavId {
    pub const fn as_str(self) -> &'static str {
        match self {
            Self::MyTasks => "my-tasks",
            Self::Today => "today",
            Self::Completed => "completed",
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum NavIconKey {
    Tasks,
    Today,
    Completed,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum TabId {
    All,
    Overdue,
    Today,
    Upcoming,
    Unscheduled,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum SortKey {
    Completed,
    Due,
    Created,
    Title,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Hash, Serialize, Deserialize)]
pub enum TaskPriority {
    #[serde(rename = "p1")]
    P1,
    #[serde(rename = "p2")]
    P2,
    #[serde(rename = "p3")]
    P3,
    #[default]
    #[serde(rename = "p4")]
    P4,
}

impl TaskPriority {
    pub const fn id(self) -> &'static str {
        match self {
            Self::P1 => "p1",
            Self::P2 => "p2",
            Self::P3 => "p3",
            Self::P4 => "p4",
        }
    }

    pub const fn label(self) -> &'static str {
        match self {
            Self::P1 => "P1",
            Self::P2 => "P2",
            Self::P3 => "P3",
            Self::P4 => "P4",
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum ViewMode {
    #[default]
    List,
    Board,
    Calendar,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum GroupBy {
    Time,
    Priority,
    List,
    None,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum PersonTone {
    Ink,
    Ash,
    Mist,
}

impl PersonTone {
    pub const fn as_str(self) -> &'static str {
        match self {
            Self::Ink => "ink",
            Self::Ash => "ash",
            Self::Mist => "mist",
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq, Default, Serialize, Deserialize)]
#[serde(default)]
pub struct ListMeta {
    pub id: String,
    pub name: String,
    pub icon: ListIconKey,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct PersonMeta {
    pub id: &'static str,
    pub name: &'static str,
    pub initial: &'static str,
    pub tone: PersonTone,
}

#[derive(Debug, Clone, PartialEq, Eq, Default, Serialize, Deserialize)]
#[serde(default)]
pub struct Subtask {
    pub id: String,
    pub title: String,
    pub done: bool,
}

#[derive(Debug, Clone, PartialEq, Eq, Default, Serialize, Deserialize)]
#[serde(default)]
pub struct Task {
    pub id: String,
    pub title: String,
    pub description: String,
    pub list_id: String,
    pub due_date: Option<String>,
    pub due_time: Option<String>,
    /// Minutes before the due time to send a system notification (`Some(0)` =
    /// at the due time); `None` disables reminders for this task.
    pub reminder_lead_minutes: Option<u32>,
    /// Signature (`due_date|due_time|lead`) of the reminder already fired or
    /// retired for this task, preventing duplicate notifications.
    pub reminder_fired_key: Option<String>,
    pub priority: TaskPriority,
    pub subtasks: Vec<Subtask>,
    pub recurrence: Option<RecurrenceRule>,
    pub recurrence_index: Option<u32>,
    pub series_id: Option<String>,
    pub done: bool,
    pub completed_at: Option<i64>,
    pub created_at: i64,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct TaskDraft {
    pub title: String,
    pub description: String,
    pub list_id: String,
    pub due_date: Option<String>,
    pub due_time: Option<String>,
    pub reminder_lead_minutes: Option<u32>,
    pub priority: TaskPriority,
    pub recurrence: Option<RecurrenceRule>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct NavItemMeta {
    pub id: NavId,
    pub label: &'static str,
    pub icon: NavIconKey,
}

#[derive(Debug, Clone, PartialEq, Eq, Default, Serialize, Deserialize)]
#[serde(default)]
pub struct AppData {
    pub lists: Vec<ListMeta>,
    pub tasks: Vec<Task>,
}
