# Changelog

Every release says what it brings and, when it breaks something, **what users must change** to upgrade.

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
