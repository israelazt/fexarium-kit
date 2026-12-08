# Meter

A real-time level made of rectangular segments.

- 24 segments, 2rem tall, `space_0_5` apart, unlit in `panel2`.
- Zones: `accent` up to −12 dBFS, `fault` from −12 to −3, `rec_dot` above −3.
- A status text next to it, in a fixed 12rem width: "Level OK", "Good, near the limit", "Too loud: move back a little" (this one in `warning_text`).
- It follows the real level, computed off the interface thread.

Code: `fx_arena::Meter`
