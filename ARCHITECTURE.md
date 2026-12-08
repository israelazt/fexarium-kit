# Fexarium Kit architecture

Defined on 2026-12-07 so that every Fexarium app, and anyone else, can share the Arena style instead of copying it. The kit only turns data into drawing and paints it. It does not know any app, the window or any service, and the compiler and a few guard tests keep it that way.

> Everything here exists, except the first release on crates.io.

## The crates

| Crate | Is | Holds | Must not |
|---|---|---|---|
| `fx-draw` | The **contract** | `Rect`, `Rgba`, `Font`, `Align`, `VAlign`, `Lines`, `Draw`, `DrawList { base, floating, text, points }`, `Frame { list, hits, access, next_wake }`, `Hit<T>`, `Access`, `trait Measure` (width, font metrics, wrapped height), text shortening and `stack` (the primary and secondary text rule). With the `testing` feature: `FakeMeasure`, `reference_lists()` | Depend on anything, know concrete colours or any app |
| `fx-tokens` | The **style**, as data | `Palette` (`DARK`, `LIGHT`, or your own), `Theme`, the rem scale, heights and strokes, `TextStyle` and the ten text styles, `motion`, the `only_tokens_in` guard. Generated from `design/system/tokens.json` by `tools/tokens.py` | Draw; depend on anything but `fx-draw` |
| `fx-assets` | The **bytes** | Saira Condensed ×4, Inter Regular (feature `extended-scripts`), Iosevka Charon Mono Regular (feature `mono`), `KIT_ICONS` (the Lucide glyphs the kit uses), and their license texts | Hold logic |
| `fx-arena` | The **components** | `State`, `FocusRing`, motion curves, and the components of the design system: `PrimaryAction`, `SecondaryButton`, `IconButton`, `SegmentedControl`, `Switch`, `ListRow`, `Field`, `Select`, `Slider`, `Toast`, `FaultBanner`, `Badge`, `StatusDot`, `Card`, `Meter`, `Progress`, `SectionTitle`, `Logo` | Decide what a press does; take app types or untranslated text |
| `fx-shell` | The **layouts** | Window frame (`ShellSlots`, `Zone`), `Header` (modes or tabs), `StatusBar`, `SidePanel`, the action footer | Paint the app's content |
| `fx-paint-win` | The Windows **painter** | `Painter` (on the app's D3D11 texture, or `for_window`), `impl Measure` with a cache, `snapshot`, `compare`, and with `testing`: `CountingAlloc` (it needs `unsafe`) and `bench` | Know the components. It is the only crate with `windows` and with `unsafe` |
| `fx-ui` | Portable **facade** | `pub use` of draw, tokens, assets, arena and shell | Own code |
| `fx-win` | Windows **facade** | `pub use` of `fx-paint-win` | Own code |
| `fx-gallery` (binary, not published) | The **showcase** | One page per group and component, as PNG or in a window; `--idle` and `--startup` to measure | Logic beyond building the pages |

**Allowed dependencies.** A guard test checks this table; anything else fails `cargo test`:

| Crate | May depend on |
|---|---|
| `fx-draw` | nothing |
| `fx-assets` | nothing |
| `fx-tokens` | `fx-draw` |
| `fx-arena` | `fx-draw`, `fx-tokens`, `fx-assets` |
| `fx-shell` | `fx-draw`, `fx-tokens`, `fx-assets`, `fx-arena` |
| `fx-paint-win` | `fx-draw`, `fx-assets`, `windows`, `windows-numerics` |
| `fx-ui` | `fx-draw`, `fx-tokens`, `fx-assets`, `fx-arena`, `fx-shell` |
| `fx-win` | `fx-paint-win` |
| `fx-gallery` | `fx-ui`, `fx-win`, `winit` (0.30, the version the apps use) |
| any `[dev-dependencies]` | crates of the kit; nothing external |

```
   fx-gallery ──> fx-ui, fx-win, winit
   fx-ui ───────> fx-shell ──> fx-arena ──> fx-tokens ──> fx-draw
                                   └──────> fx-assets
   fx-win ──────> fx-paint-win ──> fx-draw, fx-assets, windows
```

Arrows only point down. An app depends only on the facades: its interface crate on `fx-ui`, its Windows crate on `fx-win`.

## How a frame works

1. The app builds its model, as usual.
2. Its interface crate calls `fx_ui::shell::frame(area, …)`, which returns the `header`, `body` and `footer` slots. In each slot it draws with `fx_ui::arena` components, which write into a `Frame`: a `DrawList`, the app's `Hit<Target>`s, the accessibility nodes and `next_wake`.
3. Its Windows crate hands the `DrawList` to `fx_win::Painter::paint`. If the list equals the last one, the painter returns `Skipped` and does not touch the GPU.
4. The app's loop sleeps until the next input or until `next_wake` (`ControlFlow::WaitUntil`).
5. A click is resolved with `hit_at(&frame.hits, x, y)`, which returns the app's target. **What that target does is up to the app**, never the kit.

## Rules

1. **No dependencies** in the portable crates. `fx-paint-win` uses only `windows` (and its `windows-numerics` for Direct2D points), in the version of `[workspace.dependencies]`, the same one the apps use, so a binary holds one copy.
2. **Portable by default.** Everything but `fx-paint-win`, `fx-win` and `fx-gallery` builds on Linux in CI and has `#![forbid(unsafe_code)]`.
3. **No allocations per frame** when nothing changed, checked with `CountingAlloc` on every gallery page.
4. **The kit knows no app.** No file under `crates/` names one. Components take neutral data (`accent: Rgba`, never an app's mode enum) and already translated text.
5. **Only tokens hold colours and sizes.** Components read them from `Theme` and the scale. `fx_tokens::guard::only_tokens_in` checks it, in the kit and in any app that wants it.
6. **Icons are Lucide.** The kit publishes `KIT_ICONS`; each app subsets its own `lucide.ttf` with that list plus its own.
7. **Guards** in `crates/fx-draw/tests/architecture.rs`:
   - allowed dependencies per crate;
   - at most 400 production lines per file (1000 in `tests.rs`);
   - no `println!`;
   - `windows` and `unsafe` only in `fx-paint-win`;
   - no app names.
8. **Public API quality:**
   - `#![deny(missing_docs)]`;
   - a declared and tested `rust-version`;
   - `cargo semver-checks` before every release;
   - every example builds in CI.
9. **Versions:** `0.x.y` releases on crates.io. A breaking change bumps `x`, and `CHANGELOG.md` says what users must change.
10. **Errors:** `Result<_, String>`, only in `fx-paint-win`. Everything else is pure functions that cannot fail.

## Where things go

| I want… | It goes in |
|---|---|
| A new kind of drawing (another shape) | `fx-draw/src/draw.rs`, and how to paint it in `fx-paint-win`. Ask first: the contract is the most expensive thing to change |
| A colour or a size | `design/system/tokens.json`, then `python tools/tokens.py`. Never in a component, never by hand in `generated.rs` |
| A text style | `fx-tokens/src/type_scale.rs` |
| A component | Its guide in `design/system/components/<Name>/` first, then `fx-arena/src/<component>.rs`, with its tests and its `fx-gallery` page |
| A layout (frame, header, footer, panel) | `fx-shell` |
| An icon a component uses | `fx-assets::KIT_ICONS`, and in `fx-arena` by its name |
| A colour or a screen of one app only | That app, not the kit |
| Window, tray, global hotkeys, settings | Each app (outside the kit) |
| A performance benchmark | `examples/bench_*.rs` |

## Writing your own painter

A painter takes a `DrawList` and implements `fx_draw::Measure`. It does not know the components. All numbers are physical pixels.

**Order.** Paint `base` first and then `floating`, each in the order of the list (`DrawList::items` does this). `Rgba::a` is normal alpha blending.

**Commands.**

| Command | How |
|---|---|
| `Fill` | The exact pixels of `area`. No antialiasing, no rounding of corners |
| `Disc` | The ellipse inscribed in `area`, antialiased |
| `Shape` | A filled polygon through `DrawList::shape_points(span)`, closed, antialiased. Only logos use it |
| `Icon` | The glyph of the app's icon font at `size_px`, centred in `area`. Without an icon font, nothing |
| `Text` | See below |

**Text.**

- The string is `DrawList::str(span)`.
- `Font::family` is the interface font (Saira Condensed) or the monospaced one; `size_px` is the em size; `tracking` is extra space after each letter in thousandths of an em.
- `tabular` asks for figures of equal width. Saira Condensed has no tabular figures of its own: pad each digit to the width of the widest one.
- `Align` places the line within the width of `area`.
- `VAlign::Top` puts the first baseline at `area.y + ascent`. `VAlign::Center` centres the **capitals** (not the font's box): the baseline goes at `area.y + (area.h - lines_below + cap_height) / 2`, where `lines_below` is the number of lines after the first times the line height.
- `Lines::One` is one line; what does not fit in the width is cut and ends in "…". `Lines::Wrap` breaks at words, `line_height_px` from baseline to baseline, at most `max` lines, the last one ending in "…" if there is more.
- Clip to the sides of `area`. Leave room above and below for accents and descenders, which may fall outside it.

**Measure.** `width` is what one line of the text takes, with tracking and tabular padding, rounded up. `metrics` gives `ascent`, `descent` and `cap_height` in pixels. `wrapped_height` is the number of lines at a width times the line height.

**Skipping.** `DrawList` is comparable: if it equals the one already on the target, do not paint.

**Checking.** `fx_draw::testing::reference_lists()` (feature `testing`) gives small lists at fixed positions that use every command and both layers. Paint them and look; then paint the gallery's pages with your painter and compare with `design/shots/`.
