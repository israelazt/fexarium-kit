# ListRow

A selectable list row: scenes, takes, sessions, notes, files in a tree.

- Full width, `height_medium` (or `height_status` in dense lists such as trees), padding `0 space_2`. `space_0_35` between the name and the value under it (see "Primary and secondary text" in the guide).
- Current: `panel2` background and a bottom bar of `stroke_mark` in `accent_text`. Others: transparent or `panel` background, and a transparent bar or a 1px separator in `line`.
- Every row has the same size: the current one does not stick out or change width.
- `aria-current` or `aria-selected` on the current row.

Code: `fx_arena::ListRow`
