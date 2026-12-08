# SegmentedControl

A group of adjoining buttons to pick one value. Replaces drop-down lists when there are few options.

- `height_compact`, padding `0 space_2` (or `0 space_1` in dense bars), no gap between buttons.
- Selected: `accent` background and `on_accent` text. Unselected: `panel2` background and `text` text.
- `aria-pressed` on each button and `role="group"` with a name on the container.
- The change applies at once, with no Save button.

Code: `fx_arena::SegmentedControl`
