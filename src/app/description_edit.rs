//! Shared character-limit enforcement for multiline task description editors.

use std::sync::Arc;

use iced::widget::text_editor;

use crate::logic::limits::MAX_TASK_DESCRIPTION_CHARS;

/// Applies an editor action while keeping the content within the task description limit.
pub(super) fn apply_description_action(
    content: &mut text_editor::Content,
    action: text_editor::Action,
) {
    let selected_chars = content
        .selection()
        .map(|selected| selected.chars().count())
        .unwrap_or(0);
    let current_chars = content.text().chars().count();
    let remaining =
        MAX_TASK_DESCRIPTION_CHARS.saturating_sub(current_chars.saturating_sub(selected_chars));
    if let text_editor::Action::Edit(edit) = &action {
        match edit {
            text_editor::Edit::Insert(_) | text_editor::Edit::Enter | text_editor::Edit::Indent
                if remaining == 0 =>
            {
                return;
            }
            text_editor::Edit::Paste(text) => {
                if remaining == 0 {
                    return;
                }
                if text.chars().count() > remaining {
                    let truncated: String = text.chars().take(remaining).collect();
                    content.perform(text_editor::Action::Edit(text_editor::Edit::Paste(
                        Arc::new(truncated),
                    )));
                } else {
                    content.perform(action);
                }
                return;
            }
            _ => {}
        }
    }
    content.perform(action);
}
