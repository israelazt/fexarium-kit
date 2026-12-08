//! What a control looks like right now. The app keeps this; components only read it.

/// Pointer, focus and availability of one control.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct State {
    /// The pointer is over it.
    pub hover: bool,
    /// It is being pressed.
    pub pressed: bool,
    /// The keyboard focus is on it.
    pub focused: bool,
    /// It answers. A disabled control has no hover and no focus.
    pub enabled: bool,
    /// How long the pointer has been over it, for the animations.
    pub hover_ms: u32,
}

impl Default for State {
    fn default() -> Self {
        Self::IDLE
    }
}

impl State {
    /// Enabled, with nothing on it.
    pub const IDLE: Self = Self {
        hover: false,
        pressed: false,
        focused: false,
        enabled: true,
        hover_ms: 0,
    };

    /// Under the pointer long enough for any animation to have ended.
    pub const HOVER: Self = Self {
        hover: true,
        hover_ms: u32::MAX,
        ..Self::IDLE
    };

    /// With the keyboard focus.
    pub const FOCUSED: Self = Self {
        focused: true,
        ..Self::IDLE
    };

    /// Not answering.
    pub const DISABLED: Self = Self {
        enabled: false,
        ..Self::IDLE
    };

    /// The state with what a disabled control cannot have taken away.
    pub fn effective(self) -> Self {
        if self.enabled {
            self
        } else {
            Self::DISABLED
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_disabled_control_has_no_hover_and_no_focus() {
        let state = State {
            enabled: false,
            ..State {
                focused: true,
                ..State::HOVER
            }
        };
        assert_eq!(state.effective(), State::DISABLED);
    }
}
