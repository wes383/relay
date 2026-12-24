//! Shared overlay infrastructure: backdrop, dialogs, alert dialogs, and sheets.

mod alert_dialog;
mod anchored;
mod anchored_overlay;
mod context_menu_layer;
mod dialog;
mod dropdown;
mod focus;
mod header;
mod layer;
mod popover;
mod select;
mod sheet;
mod style;
mod toast;

pub use alert_dialog::{AlertDialogProps, alert_dialog_layer};
pub use anchored::{AnchorAlign, Anchored};
pub(crate) use context_menu_layer::context_menu_layer;
pub use dialog::{DialogProps, dialog_layer};
pub use dropdown::{MenuEntry, MenuItem, MenuItemVariant, dropdown_menu, dropdown_menu_with_width};
pub use focus::{DismissPolicy, FocusReturn, is_escape, is_escape_key};
pub use layer::{backdrop, backdrop_with_opacity, center_layer};
pub use popover::{POPOVER_WIDTH, PopoverOptions, popover, popover_with_options};
pub use select::{SelectConfig, SelectEvents, SelectOption, SelectVariant, select};
pub use sheet::{SheetProps, SheetSide, sheet_layer};
pub use toast::{TOAST_DURATION_MS, ToastEntry, toast_layer};
