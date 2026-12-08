# Fexarium Kit

The shared design system of the **Fexarium** desktop apps, built in Rust for Windows. Its style is called **Arena**. It collects what kept repeating across the apps, so every new app starts from the same pieces and feels like part of the same family.

It is the visual reference for the `fx-*` crates: the token and component names here are the ones the crates expose. Colour names match `fx_tokens::Palette`.

## The signature: straight, with a mark

- **Rectangles only** (except the brand, see below). No diagonals, polygons, octagons, notches or rounded corners (`square` = 0px).
- **The 4px mark.** The active element (mode, current row, scene, take) carries a `stroke_mark` (4px) bar along its bottom edge, in `accent_text`. It is not filled with mint: the fill is reserved for the primary action and the selected option.
- **One primary action per screen.** It is the largest mint piece (`PrimaryAction`). Settings has none.
- **Pieces separated by the background.** Header, panels and footers are `panel` blocks on `background`, with the background showing between them. They never stack on top of each other.

## Colour

- Two themes: **dark** (main) and **light**. Every colour token has a value in both, or is shared.
- Mint `accent` (#00E5A8) is the same in both themes as a fill. As text or a bar, use `accent_text`, which is #00583F in the light theme because mint has no contrast on white.
- `rec` and `rec_dot` are only for recording and for an excessive level. `error` is a different, calmer red.
- No state is shown with colour alone: there is always text, an icon or a shape.
- Text contrast of at least 4.5:1 in both themes.
- No gradients, shadows, blurs or transparency, except `scrim` behind dialogs and capture regions.

## Scale

- **1rem = 16px** logical at 100 % Windows scaling. Everything in whole or half rem from the scale: `space_0_35`, `space_0_5`, `space_1`, `space_2`, `space_3`, `space_4`, `space_6`, `space_8`.
- Control heights: `height_compact` 3rem (minimum target for controls with text; icon-only buttons follow the Windows sizes, 32px tall), `height_medium` 4rem, `height_primary` 6rem, `height_status` 2rem.
- The only px values are strokes and the window button width: `stroke_mark` 4px, `stroke_frame` 3px, `stroke_field` 2px, `stroke_separator` 1px, `window_button_width` 46px.
- Usual outer content margin: `space_2`. Bars and panels do touch the window edge.
- No text below 1rem.

## Typography

- **Saira Condensed** (500 to 800) for the whole interface, bundled with the app, never downloaded at run time. Fallback: Arial Narrow.
- **Iosevka Charon Mono** for paths, symbols, hashes, diffs and terminals.
- Titles in uppercase and 800: `display`, `action`, `title`, `brand`. Running text in sentence case: `toast`, `row`, `body`, `data`.
- Changing figures (clocks, percentages, counters) use tabular figures.

## Primary and secondary text

Every element with a primary text and a secondary text under it (primary action, buttons, rows, panels, cards, banners) follows the same rule:

- **A `space_0_35` (0.35rem) gap** between the primary and the secondary text.
- **Measured from the letters, not the boxes.** The 0.35rem go from the primary text's **baseline** to the secondary text's **cap height**. A font's box reserves room for accents above and descenders (g, p, j) below, and Saira Condensed reserves a lot: measured between boxes, the visible gap would be several times larger.
- **In the painter:** with DirectWrite's font metrics (`capHeight`, `descent`, `designUnitsPerEm`), the secondary baseline goes at `primary baseline + 0.35rem + secondary cap height`. Accents and descenders may reach into the gap; that is intended.
- **In CSS** (the previews): `text-box: trim-both cap alphabetic` with a line height of 1 on both texts.
- If the secondary text wraps, use a 1.25 line height between its lines; the rule only looks at its first line.
- The icon, if any, goes on the left, vertically centred on the block of both texts.
- Both texts are left-aligned with each other.

## Motion and focus

| What | How |
|---|---|
| Show or hide panels and controls | 220 ms, `cubic-bezier(.2,.9,.2,1)`, movement or width only |
| Pointer over a large button | Rises 4px in 120 ms and returns on press |
| Pointer over a small control | 75 % opacity |
| Windows reduced motion | Everything immediate |
| Focus | A 2px outline in the control's own text colour, inset |

No animation may affect the latency or the frames of a game or a video.

## Icons

- **Lucide** for everything: 24 grid, stroke 2, round caps and joins, `currentColor`. ISC licence.
- Sizes: 16px in icon-only buttons (as in Windows), dense rows and badges; 24px inside buttons with text; 32px in 6rem actions.
- Fills in only two cases: the record `circle` (filled with `rec_dot`) and the stop `square` (filled with white).
- Fixed meanings across the family: minimise `minus`, restore `square`, close `x`, show panel `panel-right`, hide panel `chevrons-right`, new `plus`, search `search`, export `download`, delete `trash-2`, stale `hourglass`, verify `check`, retire `archive`, visible `eye`/`eye-off`, lock `lock`/`lock-open`.
- Icon-only buttons always have an accessible name.

## Brand

- Logos and icons live in the **fexarium-brand** repository (`logos/` and `icons/`). The kit uses them as they are; they are never redrawn.
- **The brand is the only exception to rectangles.** The initial is slanted (it moves 46.6 across for every 100 up) and carries three parallel mint stripes; the compact version has a single bar.
- Versions: full (above 32px), compact (16 to 32px), dark, light and mono (`currentColor`). See `Logo`.
- The app icon is an `icon_tile` tile with `app_icon` corners and the logo inside. See `AppIcon`.
- In the header: the compact logo, 24px tall, next to the name in `brand`.
- The app name is written in uppercase in the header: LUMINIFEX, DICTIFEX.

## Voice

- Write the interface in the app's language. Short sentences, no needless jargon.
- Text says what happened and what to do: "Microphone disconnected. The console and the camera are still recording."
- Never invent a value: if it is not available, it is not shown.
- Notices do not open windows or demand an answer, unless work could be lost.
- Confirm in place, not in dialogs: "Delete Match?" on the button itself.

## Components

| Group | Components |
|---|---|
| Structure | Header, StatusBar, SidePanel, SectionTitle |
| Actions | PrimaryAction, SecondaryButton, IconButton, SegmentedControl, Switch |
| Navigation | ListRow |
| Inputs | Field, Select, Slider |
| Status | Toast, FaultBanner, Badge, StatusDot |
| Data | Card, Meter, Progress |
| Brand | Logo, AppIcon |

Each one has its own guide with sizes, states and tokens.

## Accessibility

- Everything works with the keyboard. Single-letter shortcuts do nothing while typing in a field.
- Nothing is cut off at 100, 125 and 150 % Windows scaling, in any supported language.
- In narrow windows, columns and footers wrap; text is never shrunk and actions are never cut.

## Rules carried from the apps

Rules the apps already followed that the sections above did not say. The number in brackets is the rule's origin. Where one disagreed with this guide, the guide won.

- **Tabular figures** are padded to the width of the widest one when the font has none of its own. (V4)
- **The window** is dragged from anywhere in the header that is not a control, including the background between its two pieces; a double click there maximises or restores. It resizes from a 6px border. (V6)
- **When the height is not enough,** the main column scrolls and brings the focus into view; header and footer stay. Text is not cut. (V7)
- **A new toast replaces the one showing.** It takes no clicks and no focus. (V15)
- **Shortcuts do not act** while the focus is in a text field or an open dialog. (V16)
- **The pointer's 75 % is a mix** with the colour underneath, not transparency. (V17)
- **The focus outline shows only** when the focus arrived by keyboard. (V18)
- **Nothing is painted at rest.** A window paints when what it shows changes; live meters and playheads ask for 30 frames a second at most. (V19)

## In the code

| In this guide | In Rust |
|---|---|
| Colour tokens | `fx_tokens::Palette`, `DARK`, `LIGHT` |
| Spaces, heights, strokes | `fx_tokens::scale` |
| Text styles | `fx_tokens::DISPLAY` … `TERMINAL` |
| Motion | `fx_tokens::motion`, `fx_arena::motion` |
| Primary and secondary text | `fx_draw::text::stack`, `fx_arena::two_lines` |
| Keyboard focus | `fx_arena::FocusRing`, `focus_outline` |
| Components | `fx_arena::<Name>`, `fx_shell::<Name>` (each guide ends with its `Code:` line) |

`tokens.json` is the source of the generated Rust: change it there and run `python tools/tokens.py`.
