# Fexarium Kit

A small, fast immediate-mode UI kit for Rust, with an opinionated design system called **Arena**: straight rectangles, no shadows, Saira Condensed, Lucide icons, and a 4 px bar for whatever is active. It is the shared interface of the [Fexarium](https://github.com/israelazt/fexarium) apps, and it is meant to be useful to anyone else too.

> **Status: design only.** There is no code yet. The crates below are the agreed architecture; the first release will be `0.1.0` on crates.io.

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
| `fx-gallery` | Every component as a PNG, in both themes and three scales (not published) |

## Goals

- **Light.** The portable crates depend on nothing but `std`. The painter depends only on `windows`. The kit adds at most 400 KB to a release binary, about 205 KB of which are fonts.
- **Fast.** No allocations to build a frame that did not change, no repaint of an identical frame, 0 % CPU when idle, and cached text measurement.
- **Easy to add.** Two dependencies, and one line to change to upgrade.
- **Open.** Bring your own palette, or write your own painter (wgpu, Skia, another OS) against the same draw list.

## What it is not

- **Not a window framework.** Your app owns the window, the event loop and the system integration. The kit turns data into a draw list, and paints it.
- **No automatic layout engine.** Layouts are functions that split rectangles.
- The included painter is **Windows only**. Everything else is portable.

## Usage (from `0.1.0`)

```toml
# Your workspace's Cargo.toml
[workspace.dependencies]
fx-ui  = "0.1"
fx-win = "0.1"
```

```toml
# The crate that builds the interface        # The crate that talks to Windows
fx-ui.workspace = true                        fx-win.workspace = true
```

To work against a local checkout of the kit, put this in your `.cargo/config.toml` (and keep that file out of git):

```toml
[patch.crates-io]
fx-ui  = { path = "../fexarium-kit/crates/fx-ui" }
fx-win = { path = "../fexarium-kit/crates/fx-win" }
```

## License

MIT, see [`LICENSE`](LICENSE). The bundled fonts and icons keep their own licenses (SIL Open Font License 1.1 for Saira Condensed and Inter, ISC for Lucide), listed in `THIRD_PARTY.md`.
