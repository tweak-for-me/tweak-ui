# tweak-ui

A themable UI kit for GPUI and the web (Vue, `web/`), their storybooks and the GPUI fork it draws with. What it is: `README.md`; plan and decisions: `DESIGN.md`.

## Commands

- `scripts\check.ps1` - the gate before work is done: `cargo fmt` check, clippy with warnings denied (native workspace and wasm32 `tweak-ui` library), every test (debug: the fork's debug assertions panic only there), then `pnpm --dir web verify` once `web` is installed.
- `pnpm --dir web/gallery dev` - the web kit's storybook; `pnpm --dir web/theme build` rebuilds the committed `dist/theme.wasm` after a theme change; `TWEAK_BLESS=1 cargo test -p tweak-theme css` rewrites the web kit's default theme.
- `cargo run` - the gallery; `STORY=form/checkbox` opens that story, `TWEAK_TWEAKS=0` closes the tweaks dock, `TWEAK_KNOBS='{..}'` lays keys over `theme.json` for the run.
- `cargo build -p tweak-gallery --features shot`, then `TWEAK_SHOT=out.png` (with `STORY`, `TWEAK_KEYS="tab enter"`) saves the first frames of the gallery and quits.

## Invariants

- The kit names no app: code, comments, stories and the fork stay neutral. An app's own copy and art stay in its repository.
- Apps take the kit by path from a sibling checkout and repeat the `[patch.crates-io]` lines; a change that alters them is a breaking change for every app.

## Rules

- `.claude/rules/` holds one file per slice (`kit.md`, `fork.md`, `web.md`), loaded when a matching file is read.
- A change to a public surface or an invariant updates the matching rule file and `DESIGN.md` in the same change.
