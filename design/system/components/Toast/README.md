# Toast

A confirmation that appears and leaves on its own, without interrupting.

- Centred `space_6` from the top edge, at least `height_medium`, padding `space_1 space_2`, text in `toast` (32px 800).
- Inverted colours: `text` background, `panel` text.
- It does not block clicks or take focus, and sits in an `aria-live="polite"` region. It leaves after 2.2 s (2.6 s while gaming). A new one replaces the previous one.
- It states what happened with the real value: "Saved as 3 separate files". "Saved" only once the data is safe.

Code: `fx_arena::Toast`
