# Header

Top bar of every Fexarium app: brand and modes on the left, status and window buttons on the right.

## Anatomy
- **Left piece:** at least `height_medium` (4rem), `panel` background, padding `0 space_2`, gap `space_2`. Compact logo, the app name in the `brand` style, and the modes.
- **Modes:** 4rem buttons without a background, padding `0 space_2`. Active: `text`, weight 800 and a bottom bar of `stroke_mark` in `accent_text`. Inactive: `text_secondary`, 600 and a transparent bar so the height does not change.
- **Right piece:** `height_status` (2rem, the height of the Windows title bar), `panel` background, left padding `space_2`. Technical status in `data`, app actions, and the 46 × 32px window `IconButton`s (Lucide `minus`, `square`, `x` at 16px).
- The `background` shows between the two pieces. They never overlap.

## Rules
- Same position in every mode. Hidden in full screen.
- The window can be dragged from the header.
- Icon-only buttons always have an accessible name.

Code: `fx_shell::Header`
