# IconButton

An icon-only button at the size Windows uses: a 16px Lucide icon and an accessible name.

- **App buttons** (menu, show panel, new scene…): 2 × 2rem (32 × 32px), 16px icon.
- **Window buttons** (minimise, restore, close): `window_button_width` (46px) × `height_status` (32px), 16px icon, as in the Windows 11 title bar. Close turns `close_hover` with a white icon under the pointer.
- No background, `text` colour. On hover, a `panel2` background (the icon alone at 75 % opacity).
- Focus: a `stroke_field` outline in the control's own text colour, inset.
- Always with an `aria-label` in the app's language.

Code: `fx_arena::IconButton`
