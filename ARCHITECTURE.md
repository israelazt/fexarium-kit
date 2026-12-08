# Fexarium Kit architecture

Defined on 2026-12-07 so that every Fexarium app, and anyone else, can share the Arena style instead of copying it. The kit only turns data into drawing and paints it. It does not know any app, the window or any service, and the compiler and a few guard tests keep it that way.

> This is the **agreed** architecture. The crates do not exist yet.

## The crates

| Crate | Is | Holds | Must not |
|---|---|---|---|
| `fx-draw` | The **contract** | `Rect`, `Rgba`, `Font`, `Align`, `VAlign`, `Lines`, `Draw`, `DrawList { base, floating, text, points }`, `Frame { list, hits, access, next_wake }`, `Hit<T>`, `Access`, `trait Measure` (width, font metrics, wrapped height), text shortening and `stack` (the primary and secondary text rule). With the `testing` feature: `FakeMeasure`, `CountingAlloc`, `reference_lists()` | Depend on anything, know concrete colours or any app |
| `fx-tokens` | The **style**, as data | `Palette` (`DARK`, `LIGHT`, or your own), `Theme`, the rem scale, heights and strokes, `TextStyle` and the ten text styles, `motion`, the `only_tokens_in` guard. Generated from `design/system/tokens.json` by `tools/tokens.py` | Draw; depend on anything but `fx-draw` |
| `fx-assets` | The **bytes** | Saira Condensed ×4, Inter Regular (feature `extended-scripts`), Iosevka Charon Mono Regular (feature `mono`), `KIT_ICONS` (the Lucide glyphs the kit uses), and their license texts | Hold logic |
| `fx-arena` | The **components** | `State`, `FocusRing`, motion curves, and the components of the design system: `PrimaryAction`, `SecondaryButton`, `IconButton`, `SegmentedControl`, `Switch`, `ListRow`, `Field`, `Select`, `Slider`, `Toast`, `FaultBanner`, `Badge`, `StatusDot`, `Card`, `Meter`, `Progress`, `SectionTitle`, `Logo` | Decide what a press does; take app types or untranslated text |
| `fx-shell` | The **layouts** | Window frame (`ShellSlots`, `Zone`), `Header` (modes or tabs), `StatusBar`, `SidePanel`, the action footer | Paint the app's content |
| `fx-paint-win` | The Windows **painter** | `Painter` (on the app's D3D11 texture, or `for_window`), `impl Measure` with a cache, `snapshot`, `compare` | Know the components. It is the only crate with `windows` and with `unsafe` |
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
| `fx-paint-win` | `fx-draw`, `fx-assets`, `windows` |
| `fx-ui` | `fx-draw`, `fx-tokens`, `fx-assets`, `fx-arena`, `fx-shell` |
| `fx-win` | `fx-paint-win` |
| `fx-gallery` | `fx-ui`, `fx-win`, `winit` (0.30, the version the apps use) |
| any `[dev-dependencies]` | `fx-draw` with `testing`; nothing external |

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

1. **No dependencies** in the portable crates. `fx-paint-win` uses only `windows`, in the version of `[workspace.dependencies]`, the same one the apps use, so a binary holds one copy.
2. **Portable by default.** Everything but `fx-paint-win`, `fx-win` and `fx-gallery` builds on Linux in CI and has `#![forbid(unsafe_code)]`.
3. **No allocations per frame** when nothing changed, checked with `CountingAlloc` in CI.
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

To be written when the painter exists. It will describe the full contract a painter must honour (paint order, the `floating` layer, text clipping, where the baseline goes for `VAlign::Top` and `VAlign::Center`, wrapping, letter spacing and tabular figures, `Disc`, `Shape`, alpha, what `Measure` must return) and how to check a painter against `fx_draw::testing::reference_lists()`.
