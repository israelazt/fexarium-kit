# IconButton

An icon-only button at the size Windows uses: a 16px Lucide icon and an accessible name.

- **App buttons** (menu, show panel, new scene…): 2 × 2rem (32 × 32px), 16px icon.
- **Window buttons** (minimise, maximise or restore, close), the same in every app: `window_button_width` (48px) × `height_status` (32px), 13.6px icon. Under the pointer, minimise and maximise are washed with `text` at 16 % (28 % while held); close turns `close_hover` with a white icon.
- No background, `text` colour. On hover, an app button has a `panel2` background (the icon alone at 75 % opacity).
- Focus: a `stroke_field` outline in the control's own text colour, inset.
- Always with an `aria-label` in the app's language.

Code: `fx_arena::IconButton`
