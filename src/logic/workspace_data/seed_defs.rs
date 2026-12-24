//! Localized seed lists, tasks, and subtasks.

use crate::logic::i18n::Locale;

use super::types::{ListIconKey, TaskPriority};

#[derive(Debug, Clone, Copy)]
pub(crate) struct LocalizedText {
    pub zh: &'static str,
    pub en: &'static str,
}

impl LocalizedText {
    pub(crate) const fn get(self, locale: Locale) -> &'static str {
        match locale {
            Locale::Zh => self.zh,
            Locale::En => self.en,
        }
    }
}

pub(crate) struct SeedListDef {
    pub id: &'static str,
    pub icon: ListIconKey,
    pub name: LocalizedText,
}

pub(crate) struct SeedSubtaskDef {
    pub id: &'static str,
    pub title: LocalizedText,
    pub done: bool,
}

pub(crate) struct SeedTaskDef {
    pub id: &'static str,
    pub list_id: &'static str,
    pub title: LocalizedText,
    pub description: LocalizedText,
    pub due_offset: i64,
    pub due_time: Option<&'static str>,
    pub priority: Option<TaskPriority>,
    pub done: Option<bool>,
    pub completed_at_offset: Option<(i64, u32, u32)>,
    pub subtasks: Option<&'static [SeedSubtaskDef]>,
}

const fn text(zh: &'static str, en: &'static str) -> LocalizedText {
    LocalizedText { zh, en }
}

pub(crate) const SEED_LIST_DEFS: &[SeedListDef] = &[
    SeedListDef {
        id: "study",
        icon: ListIconKey::Book,
        name: text("学习", "Study"),
    },
    SeedListDef {
        id: "life",
        icon: ListIconKey::Coffee,
        name: text("生活", "Life"),
    },
    SeedListDef {
        id: "health",
        icon: ListIconKey::Heart,
        name: text("健康", "Health"),
    },
    SeedListDef {
        id: "work",
        icon: ListIconKey::Briefcase,
        name: text("工作", "Work"),
    },
    SeedListDef {
        id: "ideas",
        icon: ListIconKey::Bulb,
        name: text("灵感", "Ideas"),
    },
];

const SEED_SUBTASKS_1: &[SeedSubtaskDef] = &[
    SeedSubtaskDef {
        id: "sub-1",
        title: text("摘录第 3 章的重点", "Highlight key points from Chapter 3"),
        done: true,
    },
    SeedSubtaskDef {
        id: "sub-2",
        title: text("写下 3 条行动清单", "Write 3 action items"),
        done: true,
    },
    SeedSubtaskDef {
        id: "sub-3",
        title: text("补充《深度工作》笔记", "Add notes from “Deep Work”"),
        done: true,
    },
    SeedSubtaskDef {
        id: "sub-4",
        title: text("整理目录结构", "Organize the folder structure"),
        done: false,
    },
    SeedSubtaskDef {
        id: "sub-5",
        title: text("归档到笔记库", "Archive to the notes library"),
        done: false,
    },
];

pub(crate) const SEED_TASK_DEFS: &[SeedTaskDef] = &[
    SeedTaskDef {
        id: "task-seed-1",
        list_id: "study",
        title: text(
            "整理本周读书笔记并归档",
            "Organize and archive this week’s reading notes",
        ),
        description: text(
            "把这周读过的两章内容整理成一篇短笔记，提炼出三个下周就能实践的小习惯，归档到个人笔记库。",
            "Turn the two chapters you read this week into a short note, pull out three small habits to practice next week, and archive it in your notes library.",
        ),
        due_offset: 0,
        due_time: Some("18:00"),
        priority: Some(TaskPriority::P1),
        done: None,
        completed_at_offset: None,
        subtasks: Some(SEED_SUBTASKS_1),
    },
    SeedTaskDef {
        id: "task-seed-2",
        list_id: "life",
        title: text("预约下周的牙科复查", "Book next week’s dental checkup"),
        description: text("记得带上医保卡", "Remember to bring your insurance card"),
        due_offset: 0,
        due_time: None,
        priority: Some(TaskPriority::P2),
        done: None,
        completed_at_offset: None,
        subtasks: None,
    },
    SeedTaskDef {
        id: "task-seed-3",
        list_id: "life",
        title: text(
            "给爸妈订周末的餐厅",
            "Book a weekend restaurant for Mom and Dad",
        ),
        description: text("周六中午 · 4 人", "Saturday lunch · 4 people"),
        due_offset: 0,
        due_time: None,
        priority: None,
        done: None,
        completed_at_offset: None,
        subtasks: None,
    },
    SeedTaskDef {
        id: "task-seed-4",
        list_id: "life",
        title: text(
            "整理换季衣柜，列出缺少的衣物",
            "Sort seasonal clothes and list missing items",
        ),
        description: text("先处理冬装和外套", "Start with winter clothes and coats"),
        due_offset: 1,
        due_time: None,
        priority: None,
        done: None,
        completed_at_offset: None,
        subtasks: None,
    },
    SeedTaskDef {
        id: "task-seed-5",
        list_id: "health",
        title: text("完成 30 分钟拉伸训练", "Do a 30-minute stretching session"),
        description: text("肩颈 + 下肢拉伸", "Neck, shoulders, and lower body"),
        due_offset: 2,
        due_time: None,
        priority: None,
        done: None,
        completed_at_offset: None,
        subtasks: None,
    },
    SeedTaskDef {
        id: "task-seed-6",
        list_id: "study",
        title: text("规划下个月的阅读书单", "Plan next month’s reading list"),
        description: text("2 本虚构 + 2 本非虚构", "2 fiction + 2 nonfiction"),
        due_offset: 6,
        due_time: None,
        priority: Some(TaskPriority::P3),
        done: None,
        completed_at_offset: None,
        subtasks: None,
    },
    SeedTaskDef {
        id: "task-seed-7",
        list_id: "study",
        title: text("续借图书馆的两本书", "Renew two library books"),
        description: text("已续借到 1 月 12 日", "Renewed through January 12"),
        due_offset: -1,
        due_time: None,
        priority: None,
        done: Some(true),
        completed_at_offset: Some((-1, 20, 30)),
        subtasks: None,
    },
    SeedTaskDef {
        id: "task-seed-8",
        list_id: "life",
        title: text(
            "给绿植浇水并修剪黄叶",
            "Water the plants and trim yellow leaves",
        ),
        description: text("龟背竹和琴叶榕", "Monstera and fiddle-leaf fig"),
        due_offset: -2,
        due_time: None,
        priority: None,
        done: Some(true),
        completed_at_offset: Some((-2, 19, 10)),
        subtasks: None,
    },
    SeedTaskDef {
        id: "task-seed-9",
        list_id: "health",
        title: text("晚饭后散步 20 分钟", "Take a 20-minute walk after dinner"),
        description: text(
            "绕小区走两圈，放松一下",
            "Two laps around the neighborhood to unwind",
        ),
        due_offset: -2,
        due_time: None,
        priority: None,
        done: Some(true),
        completed_at_offset: Some((-2, 21, 5)),
        subtasks: None,
    },
    SeedTaskDef {
        id: "task-seed-10",
        list_id: "work",
        title: text(
            "整理周报并发送给负责人",
            "Compile the weekly report and send it to the lead",
        ),
        description: text(
            "同步本周进展和下周计划",
            "Share this week’s progress and next week’s plan",
        ),
        due_offset: -3,
        due_time: None,
        priority: None,
        done: Some(true),
        completed_at_offset: Some((-3, 18, 40)),
        subtasks: None,
    },
    SeedTaskDef {
        id: "task-seed-11",
        list_id: "work",
        title: text("更新下月项目排期表", "Update next month’s project schedule"),
        description: text("确认关键节点和负责人", "Confirm key milestones and owners"),
        due_offset: -4,
        due_time: None,
        priority: None,
        done: Some(true),
        completed_at_offset: Some((-4, 17, 20)),
        subtasks: None,
    },
    SeedTaskDef {
        id: "task-seed-12",
        list_id: "ideas",
        title: text("记录三个产品灵感", "Capture three product ideas"),
        description: text(
            "关于个人待办应用的交互想法",
            "Interaction ideas for a personal to-do app",
        ),
        due_offset: -5,
        due_time: None,
        priority: None,
        done: Some(true),
        completed_at_offset: Some((-5, 22, 15)),
        subtasks: None,
    },
];
