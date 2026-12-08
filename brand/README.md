<p align="center">
  <picture><source media="(prefers-color-scheme: dark)" srcset="logos/fexarium-kit-logo-dark.svg"><img src="logos/fexarium-kit-logo-light.svg" alt="Fexarium Kit" height="96"></picture>
</p>

<h1 align="center">Fexarium Visual Identity</h1>

<p align="center">
  Brand guide for the Fexarium ecosystem: logos, icons, colors and the geometric rules that tie them together.
</p>

<p align="center">
  <img src="fexarium-family-preview.png" alt="The Fexarium family" width="100%">
</p>

---

## Contents

1. [The idea](#the-idea)
2. [The family](#the-family)
3. [The grid](#the-grid)
4. [Colors](#colors)
5. [Full and compact versions](#full-and-compact-versions)
6. [Assets](#assets)
7. [How to use them](#how-to-use-them)
8. [What not to do](#what-not-to-do)
9. [How to add a new mark](#how-to-add-a-new-mark)

---

## The idea

Each Fexarium app is represented by **the initial of its name**, drawn with straight, slanted blocks.

In every letter, **one stroke breaks into three mint bars**. That is the family's signature: once you see it, you know it is a Fexarium app without reading the name.

The bars are not placed beside the letter: **they are part of the letter**. They form the arm of the F, the trail of the L, the base of the D or the center of the N. That is why each logo reads two ways: as a letter and as what the app does.

> The logos started as hand sketches and were then vectorized on a shared grid.

---

## The family

| Mark             | Letter | What it is                       | What the bars stand for                                                      |
| :--------------- | :----: | :------------------------------- | :--------------------------------------------------------------------------- |
| **Fexarium**     |   F    | The ecosystem's brand            | The arm of the F                                                             |
| **Fexarium Kit** |   FK   | Rust crate shared by all the apps | A monogram: the top bars are both the arm of the F and the arm of the K     |
| **Luminifex**    |   L    | Capture and recording            | A trail of light along the floor                                             |
| **Dictifex**     |   D    | Audio                            | An equalizer at the base of the D                                            |
| **Spectrifex**   |   S    | Video player                     | A film frame at the center of the S                                          |
| **Purifex**      |   P    | Windows optimizer                | The base of the bowl of the P                                                |
| **Novifex**      |   N    | Driver updater                   | The center of two pieces that mesh like gears                                |
| **Imperifex**    |   I    | Terminal                         | Six bars, twice as many as the others                                        |

<p align="center">
  <picture><source media="(prefers-color-scheme: dark)" srcset="logos/fexarium-logo-dark.svg"><img src="logos/fexarium-logo-light.svg" alt="Fexarium" height="56"></picture>&nbsp;&nbsp;
  <picture><source media="(prefers-color-scheme: dark)" srcset="logos/fexarium-kit-logo-dark.svg"><img src="logos/fexarium-kit-logo-light.svg" alt="Fexarium Kit" height="56"></picture>&nbsp;&nbsp;
  <picture><source media="(prefers-color-scheme: dark)" srcset="logos/luminifex-logo-dark.svg"><img src="logos/luminifex-logo-light.svg" alt="Luminifex" height="56"></picture>&nbsp;&nbsp;
  <picture><source media="(prefers-color-scheme: dark)" srcset="logos/dictifex-logo-dark.svg"><img src="logos/dictifex-logo-light.svg" alt="Dictifex" height="56"></picture>
  <br><br>
  <picture><source media="(prefers-color-scheme: dark)" srcset="logos/spectrifex-logo-dark.svg"><img src="logos/spectrifex-logo-light.svg" alt="Spectrifex" height="56"></picture>&nbsp;&nbsp;
  <picture><source media="(prefers-color-scheme: dark)" srcset="logos/purifex-logo-dark.svg"><img src="logos/purifex-logo-light.svg" alt="Purifex" height="56"></picture>&nbsp;&nbsp;
  <picture><source media="(prefers-color-scheme: dark)" srcset="logos/novifex-logo-dark.svg"><img src="logos/novifex-logo-light.svg" alt="Novifex" height="56"></picture>&nbsp;&nbsp;
  <picture><source media="(prefers-color-scheme: dark)" srcset="logos/imperifex-logo-dark.svg"><img src="logos/imperifex-logo-light.svg" alt="Imperifex" height="56"></picture>
</p>

---

## The grid

All letters are drawn **upright** on the same rectangle and then slanted 25°. This way they fill exactly the same parallelogram and look the same size.

| Rule                                   |                                                   Value |
| :------------------------------------- | ------------------------------------------------------: |
| Rectangle of each letter (upright)     |                                           **130 × 100** |
| Slant                                  |                       **25°** (`x' = x + tan(25°) · y`) |
| Final canvas of each logo (`viewBox`)  |                                         **176.6 × 100** |
| Thickness of vertical columns          |                                                  **40** |
| Width of each mint bar                 |                                                  **10** |
| Gap between bars and between pieces    |                                                   **5** |
| Group of three bars                    |                           **40** (10 + 5 + 10 + 5 + 10) |
| Thickness of horizontal strokes        | 36, or 30 in letters with more stacked pieces (P, N, S, FK) |

**Why it adds up:** the group of three bars measures 40, the same as a column. So a two-column letter (D, P, N, S) and a letter with double bars (I, FK) come to exactly the same width:

```
D, P, N, S   →  40 + 5 + 40 + 5 + 40           = 130
I, FK        →  40 + 5 + 40 + 5 + 40           = 130
L            →  85 (column + foot) + 5 + 40    = 130
```

---

## Colors

| Token        | Hex       | Use                                                                           |
| :----------- | :-------- | :---------------------------------------------------------------------------- |
| `mint`       | `#00E5A8` | Bars in the dark theme, primary buttons, selection, the 4 px bar              |
| `mint-ink`   | `#04231A` | Text and icons on top of mint                                                 |
| `mint-deep`  | `#00583F` | Bars and mint text in the light theme (regular mint has no contrast on white) |
| `night`      | `#0A121A` | Window background in the dark theme and icon background; letter in the light theme |
| `night-deep` | `#05090D` | Only behind the video in Luminifex                                            |
| `white`      | `#FFFFFF` | Letter in the dark theme                                                      |

**Official combinations:**

| Variant | Letter         | Bars           | Background |
| :------ | :------------- | :------------- | :--------- |
| `dark`  | `white`        | `mint`         | `night`    |
| `light` | `night`        | `mint-deep`    | white      |
| `mono`  | `currentColor` | `currentColor` | any        |

---

## Full and compact versions

Each mark has two drawings.

|           | Full                                          | Compact                                          |
| :-------- | :-------------------------------------------- | :----------------------------------------------- |
| **Bars**  | 3 bars of 10, gaps of 5                       | 1 block of 26 for each group                     |
| **Gaps**  | 5                                             | 12, so they do not close up at small sizes       |
| **When**  | 40 px or larger                               | From 16 to 32 px: taskbar, Explorer, title bar   |
| **Icon**  | The letter fills 70% of the square, 22% corners | The letter fills 80%, 18% corners              |

Imperifex and Fexarium Kit have **two blocks** in the compact version, one for each group of bars.

<p align="center">
  <img src="icons/luminifex-icon.svg" alt="Full icon" height="96">&nbsp;&nbsp;&nbsp;
  <img src="icons/luminifex-icon-compact.svg" alt="Compact icon" height="96">
</p>

### Optical centering

Icons center the letter by its parallelogram, so they all carry the same weight. The exception is **Luminifex**: the L leaves the top right corner empty, so its icon is centered **on the actual shape**. The size does not change, only the position. Logos always use the full canvas.

---

## Assets

```
brand/
├── icons/
│   ├── {mark}-icon.svg            Full icon, 512 × 512
│   ├── {mark}-icon-compact.svg    Compact icon, 512 × 512
│   ├── {mark}-icon-1024.png       Full icon as PNG
│   └── {mark}-icon.ico            Windows: compact at 16–32 px, full at 40–256 px
├── logos/
│   ├── {mark}-logo-dark.svg
│   ├── {mark}-logo-light.svg
│   ├── {mark}-logo-mono.svg
│   ├── {mark}-logo-compact-dark.svg
│   ├── {mark}-logo-compact-light.svg
│   └── {mark}-logo-compact-mono.svg
└── fexarium-family-preview.png
```

`{mark}`: `fexarium`, `fexarium-kit`, `luminifex`, `dictifex`, `spectrifex`, `purifex`, `novifex`, `imperifex`.

**Naming convention:** English, lowercase, separated by hyphens and with no spaces.

**About the SVGs:**

- One `<path>` per color, with one-decimal coordinates.
- No `width` or `height`: only `viewBox`, so they scale to whatever size they are given.
- They include `role="img"` and an `aria-label` with the mark's name.
- All logos share the same `viewBox` (`0 0 176.6 100`), and so do all icons (`0 0 512 512`).

---

## How to use them

### In the interface

Use `-dark` on `night` and `-light` on light backgrounds. If the logo is 32 px tall or less, use the `-compact` version.

The two Rust examples below assume the app has copied the files it needs into its own `assets/brand/` folder.

To embed a logo in the binary:

```rust
const LOGO_DARK: &str = include_str!("../assets/brand/logos/luminifex-logo-dark.svg");
const LOGO_COMPACT: &str = include_str!("../assets/brand/logos/luminifex-logo-compact-dark.svg");
```

### In the Windows executable

The `.ico` already contains both drawings, and Windows picks the right one for each size. From `build.rs`, with [`winresource`](https://crates.io/crates/winresource):

```rust
fn main() {
    if std::env::var("CARGO_CFG_TARGET_OS").as_deref() == Ok("windows") {
        let mut res = winresource::WindowsResource::new();
        res.set_icon("assets/brand/icons/luminifex-icon.ico");
        res.compile().expect("could not embed the icon");
    }
}
```

### In documentation and READMEs

GitHub shows SVGs as images, so `currentColor` does not inherit the theme's color. To make a logo change between light and dark themes, use `<picture>` (paths here are relative to the root of this repository):

```html
<picture>
  <source
    media="(prefers-color-scheme: dark)"
    srcset="brand/logos/fexarium-kit-logo-dark.svg"
  />
  <img
    src="brand/logos/fexarium-kit-logo-light.svg"
    alt="Fexarium Kit"
    height="64"
  />
</picture>
```

The `-mono` variant is for when the SVG is inlined directly in the interface code and painted with the text color. For crates.io, docs.rs or social media, use `-icon-1024.png`.

---

## What not to do

- ❌ **Change the width or spacing of the bars.** Always 10 and 5. Staggered bars and bars of different heights were tried and rejected: they do not fit in the letters where the bars are enclosed (FK, N, S, P).
- ❌ **Change the slant.** Always 25°.
- ❌ **Use `mint` on white.** The light theme takes `mint-deep`.
- ❌ **Stretch, rotate, outline or add shadows.**
- ❌ **Use the full version below 32 px.** The bars merge.
- ❌ **Move the bars.** Each letter has its fixed position.

---

## How to add a new mark

1. **Draw the initial** with straight blocks, columns of 40 and one stroke that breaks into three bars.
2. **Fit it into the 130 × 100 rectangle**, upright. If it does not fit, check that the bars and gaps add up to 40.
3. **Define the compact version:** each group of bars becomes a block of 26, with gaps of 12.
4. **Generate the 10 variants** (4 icons and 6 logos) with the names in [Assets](#assets).
5. **Check the thumbnail at 16, 24 and 32 px** on a light taskbar and on a dark one. If the letter leaves much empty space on one side, use optical centering.
6. **Add it to the table in [The family](#the-family)** and to the preview sheet.

---

<p align="center">
  <picture><source media="(prefers-color-scheme: dark)" srcset="logos/fexarium-logo-dark.svg"><img src="logos/fexarium-logo-light.svg" alt="Fexarium" height="28"></picture>
  <br>
  <sub>Fexarium · Free software</sub>
</p>
