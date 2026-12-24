//! Pure IME preedit tracking so Esc cancels composition instead of closing UI.

/// Short guard window covering platforms that deliver the preedit-cleared
/// notification immediately after the Escape key press in the same event batch.
pub const ESCAPE_GUARD_MS: i64 = 120;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ImeSignal {
    Opened,
    PreeditStart,
    PreeditClear,
    Commit,
    Closed,
}

#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct ImeState {
    preedit_active: bool,
    cleared_at_ms: Option<i64>,
}

impl ImeState {
    pub fn handle_signal(&mut self, signal: ImeSignal, now_ms: i64) {
        match signal {
            ImeSignal::Opened => {
                self.preedit_active = false;
                self.cleared_at_ms = None;
            }
            ImeSignal::PreeditStart => {
                self.preedit_active = true;
                self.cleared_at_ms = None;
            }
            ImeSignal::PreeditClear | ImeSignal::Commit | ImeSignal::Closed => {
                if self.preedit_active {
                    self.cleared_at_ms = Some(now_ms);
                }
                self.preedit_active = false;
            }
        }
    }

    pub fn preedit_active(&self) -> bool {
        self.preedit_active
    }

    pub fn blocks_escape(&self, now_ms: i64) -> bool {
        if self.preedit_active {
            return true;
        }
        self.cleared_at_ms.is_some_and(|cleared| {
            let elapsed = now_ms.saturating_sub(cleared);
            (0..ESCAPE_GUARD_MS).contains(&elapsed)
        })
    }
}
