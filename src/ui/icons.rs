//! Lucide SVG icons bundled from `assets/icons` and tinted from the palette.

use std::collections::HashMap;
use std::sync::{Mutex, OnceLock};

use iced::widget::svg::{self, Handle, Svg};
use iced::{Color, Element};

use crate::logic::workspace_data::ListIconKey;

macro_rules! define_icons {
    ($($name:ident => $slug:literal),* $(,)?) => {
        #[repr(usize)]
        #[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
        pub enum Icon {
            $($name),*
        }

        impl Icon {
            pub const ALL: &'static [Icon] = &[$(Icon::$name),*];

            pub const fn slug(self) -> &'static str {
                match self {
                    $(Self::$name => $slug),*
                }
            }

            pub fn bytes(self) -> &'static [u8] {
                match self {
                    $(Self::$name => include_bytes!(concat!(
                        "../../assets/icons/",
                        $slug,
                        ".svg"
                    ))),*
                }
            }

            pub fn handle(self) -> Handle {
                // `Handle::from_memory` re-hashes the full SVG bytes and allocates an Arc
                // on every call, so cache the 64 static handles once per process.
                static HANDLES: std::sync::OnceLock<Vec<Handle>> =
                    std::sync::OnceLock::new();
                HANDLES
                    .get_or_init(|| {
                        Icon::ALL
                            .iter()
                            .map(|icon| Handle::from_memory(icon.bytes()))
                            .collect()
                    })[self as usize]
                    .clone()
            }
        }
    };
}

define_icons!(
    ArrowLeft => "arrow-left",
    ArrowRight => "arrow-right",
    ArrowUpDown => "arrow-up-down",
    BookOpen => "book-open",
    Bookmark => "bookmark",
    Briefcase => "briefcase",
    CalendarClock => "calendar-clock",
    CalendarDays => "calendar-days",
    Camera => "camera",
    Car => "car",
    Check => "check",
    ChefHat => "chef-hat",
    ChevronDown => "chevron-down",
    ChevronLeft => "chevron-left",
    ChevronRight => "chevron-right",
    ChevronUp => "chevron-up",
    ChevronsRight => "chevrons-right",
    ChevronsUpDown => "chevrons-up-down",
    Circle => "circle",
    CircleCheck => "circle-check",
    Clock => "clock",
    Code => "code",
    Coffee => "coffee",
    Columns3 => "columns-3",
    CornerDownLeft => "corner-down-left",
    Dumbbell => "dumbbell",
    Ellipsis => "ellipsis",
    Film => "film",
    Flag => "flag",
    Folder => "folder",
    FolderInput => "folder-input",
    FolderPlus => "folder-plus",
    Gamepad2 => "gamepad-2",
    Gift => "gift",
    GraduationCap => "graduation-cap",
    HeartPulse => "heart-pulse",
    Home => "home",
    Inbox => "inbox",
    Layers => "layers",
    LayoutList => "layout-list",
    Lightbulb => "lightbulb",
    ListChecks => "list-checks",
    ListTodo => "list-todo",
    Menu => "menu",
    Music => "music",
    Palette => "palette",
    PanelLeft => "panel-left",
    PawPrint => "paw-print",
    Pencil => "pencil",
    Plane => "plane",
    Plus => "plus",
    Repeat => "repeat",
    RotateCcw => "rotate-ccw",
    Search => "search",
    Settings => "settings",
    ShoppingCart => "shopping-cart",
    Sprout => "sprout",
    SquarePen => "square-pen",
    Star => "star",
    Tag => "tag",
    Trash2 => "trash-2",
    Utensils => "utensils",
    Wallet => "wallet",
    X => "x",
);

impl ListIconKey {
    /// Maps the 30 workspace list icon keys to their Lucide SVG assets.
    pub const fn icon(self) -> Icon {
        match self {
            Self::Book => Icon::BookOpen,
            Self::Coffee => Icon::Coffee,
            Self::Heart => Icon::HeartPulse,
            Self::Briefcase => Icon::Briefcase,
            Self::Bulb => Icon::Lightbulb,
            Self::Folder => Icon::Folder,
            Self::Home => Icon::Home,
            Self::Plane => Icon::Plane,
            Self::ShoppingCart => Icon::ShoppingCart,
            Self::Utensils => Icon::Utensils,
            Self::Dumbbell => Icon::Dumbbell,
            Self::GraduationCap => Icon::GraduationCap,
            Self::Code => Icon::Code,
            Self::Music => Icon::Music,
            Self::Gamepad => Icon::Gamepad2,
            Self::Camera => Icon::Camera,
            Self::Wallet => Icon::Wallet,
            Self::Gift => Icon::Gift,
            Self::Palette => Icon::Palette,
            Self::Paw => Icon::PawPrint,
            Self::Star => Icon::Star,
            Self::Flag => Icon::Flag,
            Self::Calendar => Icon::CalendarDays,
            Self::Clock => Icon::Clock,
            Self::Bookmark => Icon::Bookmark,
            Self::Tag => Icon::Tag,
            Self::Sprout => Icon::Sprout,
            Self::ChefHat => Icon::ChefHat,
            Self::Film => Icon::Film,
            Self::Car => Icon::Car,
        }
    }
}

/// Returns an SVG widget sized to `size` and tinted with `color`.
pub fn svg_widget(icon: Icon, size: f32, color: Color) -> Svg<'static> {
    Svg::new(icon.handle())
        .width(size)
        .height(size)
        .style(move |_, _| svg::Style { color: Some(color) })
}

pub fn icon<'a, Message: 'a>(icon: Icon, size: f32, color: Color) -> Element<'a, Message> {
    svg_widget(icon, size, color).into()
}

fn stroke_adjusted_bytes(icon: Icon, stroke: f32) -> Vec<u8> {
    let source = std::str::from_utf8(icon.bytes()).expect("bundled svg utf8");
    source
        .replace("stroke-width=\"2\"", &format!("stroke-width=\"{stroke}\""))
        .into_bytes()
}

/// Returns the icon handle with its stroke width overridden, caching the
/// adjusted SVG bytes so sidebar icons are parsed only once. The common 1.9
/// stroke has a lock-free per-icon slot; other strokes share a fallback map.
fn stroked_handle(icon: Icon, stroke: f32) -> Handle {
    if (stroke - 2.0).abs() < f32::EPSILON {
        return icon.handle();
    }
    if (stroke - 1.9).abs() < 1.0e-3 {
        return thin_handle(icon);
    }
    let key = (icon, (stroke * 100.0).round() as u16);
    static CACHE: OnceLock<Mutex<HashMap<(Icon, u16), Handle>>> = OnceLock::new();
    let mut cache = CACHE
        .get_or_init(|| Mutex::new(HashMap::new()))
        .lock()
        .unwrap_or_else(|poisoned| poisoned.into_inner());
    cache
        .entry(key)
        .or_insert_with(|| Handle::from_memory(stroke_adjusted_bytes(icon, stroke)))
        .clone()
}

/// 1.9-stroke Lucide handles, initialized lazily per icon without locking.
fn thin_handle(icon: Icon) -> Handle {
    static THIN: [OnceLock<Handle>; Icon::ALL.len()] = [const { OnceLock::new() }; Icon::ALL.len()];
    THIN[icon as usize]
        .get_or_init(|| Handle::from_memory(stroke_adjusted_bytes(icon, 1.9)))
        .clone()
}

/// Returns an SVG widget that uses the parent renderer's text color and the
/// requested stroke width. Sidebar controls use this to match Web hover and
/// active color inheritance.
pub fn svg_widget_inherit(icon: Icon, size: f32, stroke: f32) -> Svg<'static> {
    Svg::new(stroked_handle(icon, stroke))
        .width(size)
        .height(size)
        .style(|_, _| svg::Style { color: None })
}

pub fn icon_inherit<'a, Message: 'a>(icon: Icon, size: f32, stroke: f32) -> Element<'a, Message> {
    svg_widget_inherit(icon, size, stroke).into()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_bundled_icon_has_unique_slug_and_nonempty_svg() {
        assert_eq!(Icon::ALL.len(), 64);
        let mut slugs: Vec<&str> = Icon::ALL.iter().map(|icon| icon.slug()).collect();
        slugs.sort_unstable();
        slugs.dedup();
        assert_eq!(slugs.len(), Icon::ALL.len());
        for &icon in Icon::ALL {
            assert!(
                std::str::from_utf8(icon.bytes())
                    .expect("utf8 svg")
                    .contains("<svg")
            );
        }
    }

    #[test]
    fn cached_handles_match_icon_bytes() {
        for &icon in Icon::ALL {
            assert_eq!(icon.handle().id(), Handle::from_memory(icon.bytes()).id());
        }
    }

    #[test]
    fn sidebar_panel_icon_matches_web_shape_and_stroke() {
        let svg = std::str::from_utf8(Icon::PanelLeft.bytes()).expect("utf8 svg");
        assert!(svg.contains("rx=\"5\""));
        assert!(svg.contains("stroke-width=\"1.9\""));
        assert!(svg.contains("M9 3v18"));
    }

    #[test]
    fn stroked_handle_overrides_bundled_stroke_width() {
        let bytes = stroke_adjusted_bytes(Icon::Search, 1.9);
        let svg = std::str::from_utf8(&bytes).expect("utf8 svg");
        assert!(svg.contains("stroke-width=\"1.9\""));
        assert!(!svg.contains("stroke-width=\"2\""));
    }

    #[test]
    fn list_icon_keys_map_to_expected_assets() {
        assert_eq!(ListIconKey::Paw.icon(), Icon::PawPrint);
        assert_eq!(ListIconKey::Book.icon(), Icon::BookOpen);
        assert_eq!(ListIconKey::Heart.icon(), Icon::HeartPulse);
        assert_eq!(ListIconKey::Bulb.icon(), Icon::Lightbulb);
        assert_eq!(ListIconKey::Gamepad.icon(), Icon::Gamepad2);
        assert_eq!(ListIconKey::Calendar.icon(), Icon::CalendarDays);
        assert_eq!(ListIconKey::Coffee.icon(), Icon::Coffee);
    }
}
