# Contributing to Fexarium Kit

Thanks for wanting to help. The kit is young, and its API may still change.

## What is welcome

- **Bug fixes**, with a test that fails before the fix and passes after it.
- **Painters for other platforms or APIs** (wgpu, Skia, macOS, Linux), as separate crates that depend on `fx-draw` and check themselves against `fx_draw::testing::reference_lists()`.
- **Documentation and examples.**

## What is decided by the maintainer

- **The Arena style:** straight rectangles, no shadows, the 4 px bar, the type scale. You can use your own palette without changing the kit.
- **The public API and the draw contract** (`fx-draw`). Open an issue before a pull request that changes them.
- **The scope.** The kit is not a window framework, has no services, and adds no dependencies to its portable crates.

## Before opening a change

1. `powershell -File tools/check.ps1` must pass: formatting, Clippy with no warnings, tests (including the architecture guards) and documentation.
2. One change per commit. Commit messages in English, in the style of `git log` (`feat(arena): …`, `fix(paint): …`).
3. Tests are named as sentences that state a behaviour (`a_disabled_control_is_never_focused`).
4. Functions under 50 lines, files under 400. Split them instead of silencing the lint.
5. Every public item has a doc comment saying what it is.
6. A change that moves a pixel updates the reference images (`cargo run -p fx-gallery -- --out design/shots`, and again with `--theme light`) and shows them before and after.

## License

By contributing, you agree that your contribution is licensed under the MIT license of the project.
