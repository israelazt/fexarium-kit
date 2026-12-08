# PrimaryAction

The largest piece on screen: the one primary action, in `accent`.

- `height_primary` (6rem), padding `0 space_2`, a 32px icon, the title in `action` (48px 800 uppercase) and, `space_0_35` below it, the hint in `data` with the shortcut (see "Primary and secondary text" in the guide).
- `accent` background, `on_accent` text. While recording: `rec` background and white text; the icon changes from a `circle` filled with `rec_dot` to a `square` filled with white.
- On hover it rises 4px in 120 ms and returns on press. With reduced motion, no movement.
- One per screen. Settings has none.

Code: `fx_arena::PrimaryAction`
