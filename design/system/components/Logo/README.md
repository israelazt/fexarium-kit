# Logo

Each app's mark: the slanted initial with three mint stripes, taken as-is from the fexarium-brand repository.

- Files: `logos/<app>-logo[-compact]-{dark,light,mono}.svg`. 100 units tall; the width varies per app.
- **Full** above 32px. **Compact** from 16 to 32px: the three stripes become one bar and the gaps open up so they do not close at that size.
- **Dark** (white `logo` + mint `accent_text`) on dark backgrounds and panels. **Light** (`logo` #0A121A + `accent_text` #00583F) on light themes. **Mono** in `currentColor` for a single ink.
- It is the only Fexarium piece with diagonals. Its slant is never copied into buttons, panels or separators. The one thing that follows it is the app's name next to it in the header, which leans 20 degrees.
- Clear space around it: at least half the logo's height.

Code: `fx_arena::Logo`
