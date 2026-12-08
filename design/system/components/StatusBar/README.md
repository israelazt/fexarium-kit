# StatusBar

A `height_status` (2rem) strip at the bottom with technical data and passive notices.

- `panel` background, padding `0 space_2`, gap `space_2`, text in `data` and `text_secondary`.
- Left: index or document data. Right: connections and times.
- A notice can be clickable, in `warning_text` with an icon: it leads to where the problem is solved.
- Never the only way to learn about an error.

Code: `fx_shell::StatusBar`
