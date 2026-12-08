# FaultBanner

A persistent notice of something that failed and keeps failing, visible even when the interface is hidden.

- `fault` background, `on_fault` text, padding `space_1 space_2`, `space_2` from the edge.
- First line in 1.5rem 800: what failed. Second line in `data`, `space_0_35` below: what still works or what to do (see "Primary and secondary text" in the guide).
- It names only what is true, and disappears once the fault is solved.
- For soft warnings inside a panel (a stale note): `band` background, icon in `warning_text` and `text` text.

Code: `fx_arena::FaultBanner`
