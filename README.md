<p align="center">
  <picture>
    <source media="(prefers-color-scheme: dark)" srcset="assets/brand/fexarium-kit-logo-dark.svg">
    <img src="assets/brand/fexarium-kit-logo-light.svg" alt="" width="200">
  </picture>
</p>

<h1 align="center">Fexarium Kit</h1>

A small, fast immediate-mode UI kit for Rust, with an opinionated design system called **Arena**: straight rectangles, no shadows, Saira Condensed, Lucide icons, and a 4 px bar for whatever is active. It is the shared interface of the [Fexarium](https://github.com/israelazt/fexarium) apps, and it is meant to be useful to anyone else too.

> **Status: `0.1.0`, the first release. Not yet on crates.io:** depend on the tag (see below). The crates build, are tested and run; as a `0.x`, the API may still change between releases.

| Dark | Light |
|---|---|
| ![A window built with the kit, dark theme](design/shots/window-dark.png) | ![Data components, light theme](design/shots/data-light.png) |

The design system (guide, tokens and one guide per component, with a static preview) is in [`design/system/`](design/system/README.md). It is the visual source of truth: the crates follow it.

## What is in it

| Crate | What it gives you |
|---|---|
| `fx-draw` | The contract: rectangles, colours, fonts, a draw list, clickable areas and a `Measure` trait for text. No dependencies |
| `fx-tokens` | The Arena style as data, generated from the design system in `design/system/`: dark and light palettes, a rem-based scale, the type scale and motion. You can bring your own palette |
| `fx-assets` | Saira Condensed (and, optionally, Iosevka Charon Mono) and the list of Lucide icons the components use, with their licenses |
| `fx-arena` | The components of the design system: primary action, buttons, segmented control, switch, field, select, slider, list row, toast, fault banner, badge, status dot, card, meter, progress, section title and logo, with keyboard focus |
| `fx-shell` | Layouts: a window frame, header (modes or tabs), status bar, side panel and action footer, which hand back the slots where your app draws |
| `fx-paint-win` | A Windows painter: Direct2D and DirectWrite on a D3D11 texture or a window |
| `fx-ui`, `fx-win` | The two crates you actually depend on: they re-export the rest |
| `fx-gallery` | Every component in a window or as PNG, in both themes and at any scale (not published) |

## Goals

- **Light.** The portable crates depend on nothing but `std`. The painter depends only on `windows` and `windows-numerics`. The fonts are about 205 KB.
- **Fast.** No allocations to build a frame that did not change, no repaint of an identical frame, 0 % CPU when idle, and cached text measurement.
- **Easy to add.** Two dependencies, and one line to change to upgrade.
- **Open.** Bring your own palette, or write your own painter (wgpu, Skia, another OS) against the same draw list.

## What it is not

- **Not a window framework.** Your app owns the window, the event loop and the system integration. The kit turns data into a draw list, and paints it.
- **No automatic layout engine.** Layouts are functions that split rectangles.
- The included painter is **Windows only**. Everything else is portable.

## Usage

Until it is on crates.io, depend on the release tag:

```toml
[dependencies]
fx-ui  = { git = "https://github.com/israelazt/fexarium-kit", tag = "v0.1.0" }
fx-win = { git = "https://github.com/israelazt/fexarium-kit", tag = "v0.1.0" }
winit  = "0.30"   # or any way you have of making a window
```

The smallest app is [`apps/fx-gallery/examples/minimal.rs`](apps/fx-gallery/examples/minimal.rs): copy it into `src/main.rs` and run it. It paints only when Windows asks, so it uses no CPU while idle.

A component is a struct with what it shows, and a `draw` call:

```rust
let save = PrimaryAction {
    title: "Save",
    hint: Some("Ctrl+S"),
    icon: ActionIcon::None,
    recording: false,
    target: Target::Save, // your own type
};
save.draw(&mut frame, &painter, &theme, area, State::IDLE);
// later, on a click:
match hit_at(&frame.hits, x, y) { Some(Target::Save) => save_it(), _ => {} }
```

- **Icons** are [Lucide](https://lucide.dev). The kit does not ship the font: cut your own with `python tools/subset_fonts.py icons --out lucide.ttf` (add your sources with `--icons-from`) and give its bytes to the painter.
- **Features:** `mono` (Iosevka Charon Mono, for code) and `extended-scripts` (Greek and Cyrillic), on both `fx-ui` and `fx-win`.
- **Your own colours:** change fields of `Theme::palette`. [`custom_theme.rs`](apps/fx-gallery/examples/custom_theme.rs) checks the contrast, and `fx-gallery --palette <file>` shows every component with them.
- **Logos:** `python tools/svg_points.py logo.svg` turns a drawing made of straight lines into a `LogoArt`.

## Seeing it

```sh
cargo run --release -p fx-gallery                    # a window with every component
cargo run --release -p fx-gallery -- --out shots     # one PNG per page
cargo run --release -p fx-gallery --example minimal
```

## Measured

On the maintainer's PC (Windows 11, discrete graphics card), 2026-12-07:

| What | Result |
|---|---|
| Building the draw list of a gallery page (65 to 227 commands) | 9 to 18 µs (p99) |
| Painting a page at 2560 × 1440 | 0.2 to 0.5 ms of CPU (median), under 0.05 ms of GPU. Most pages stay under 0.9 ms (p99); three have spikes of about 2.4 ms |
| A frame equal to the one before | about 1 µs (median), nothing sent to the GPU |
| Allocations to build an unchanged frame | 0 |
| Idle | 0 frames and 0 ms of CPU in 10 s |
| Clean release build of the kit | 17 s |
| First frame | about 14 ms of drawing, after about 240 ms creating the graphics device |

## License

MIT, see [`LICENSE`](LICENSE). The bundled fonts and icons keep their own licenses (SIL Open Font License 1.1 for Saira Condensed and Inter, ISC for Lucide), listed in `THIRD_PARTY.md`.
