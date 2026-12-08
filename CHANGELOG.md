# Changelog

Every release says what it brings and, when it breaks something, **what users must change** to upgrade.

## 0.1.1 (2026-12-08)

- The header writes the app's name leaning 20 degrees, next to its slanted logo, which is now 32 px high instead of 24.
- The dark `panel` colour is the darker one of Luminifex, `#0D1822` instead of `#142230`.
- The window buttons are the same as Luminifex's: 48 px wide, smaller icons, a wash of the text colour under the pointer and the `copy` icon to restore. **To upgrade:** cut your `lucide.ttf` again.
- `TextRun` has a new field, `slant_deg`, and `TextRun::slanted`. **To upgrade:** code that builds a `TextRun` field by field adds `slant_deg: 0`; painters of your own lean the letters by it.

## 0.1.0 (2026-12-07)

First release. Needs Rust 1.99.

- `fx-draw`: the draw contract (`DrawList`, `Frame`, hit areas, accessibility nodes, `Measure`) and the rule for a primary and a secondary text.
- `fx-tokens`: dark and light palettes, scale, type scale and motion, generated from `design/system/tokens.json`.
- `fx-assets`: Saira Condensed, and optionally Inter and Iosevka Charon Mono.
- `fx-arena`: the components of the design system, the keyboard focus ring and the hiding layer.
- `fx-shell`: window frame and zones, header, status bar, side panel and action footer.
- `fx-paint-win`: the Direct2D painter, with text caching, skipped frames, snapshots and PNG.
- `fx-ui` and `fx-win`: the two crates to depend on.
- `fx-gallery`: every piece in a window or as images, reference images, benches and examples.
- The brand of the kit in `assets/brand/`.
