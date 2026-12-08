//! The Lucide glyphs the kit uses, by their code point in the Lucide icon font.

macro_rules! icons {
    ($($(#[$doc:meta])* $const:ident = $name:literal, $glyph:literal;)*) => {
        $($(#[$doc])* pub const $const: char = $glyph;)*

        /// Name in Lucide and code point of every icon the kit draws.
        pub const KIT_ICONS: &[(&str, char)] = &[$(($name, $const),)*];
    };
}

icons! {
    /// Minimise.
    MINUS = "minus", '\u{e11c}';
    /// Maximise; filled, the stop icon.
    SQUARE = "square", '\u{e167}';
    /// Restore.
    COPY = "copy", '\u{e09e}';
    /// Close.
    X = "x", '\u{e1b2}';
    /// Show the side panel.
    PANEL_RIGHT = "panel-right", '\u{e431}';
    /// Hide the side panel.
    CHEVRONS_RIGHT = "chevrons-right", '\u{e073}';
    /// New.
    PLUS = "plus", '\u{e13d}';
    /// Search.
    SEARCH = "search", '\u{e151}';
    /// Export.
    DOWNLOAD = "download", '\u{e0b2}';
    /// Delete.
    TRASH_2 = "trash-2", '\u{e18e}';
    /// Stale.
    HOURGLASS = "hourglass", '\u{e296}';
    /// Verify.
    CHECK = "check", '\u{e06c}';
    /// Retire.
    ARCHIVE = "archive", '\u{e041}';
    /// Visible.
    EYE = "eye", '\u{e0ba}';
    /// Hidden.
    EYE_OFF = "eye-off", '\u{e0bb}';
    /// Locked.
    LOCK = "lock", '\u{e10b}';
    /// Unlocked.
    LOCK_OPEN = "lock-open", '\u{e10c}';
    /// Record.
    CIRCLE = "circle", '\u{e076}';
    /// Open a list.
    CHEVRON_DOWN = "chevron-down", '\u{e06d}';
    /// Information and soft warnings.
    INFO = "info", '\u{e0f9}';
}
