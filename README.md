# Converter Studio

A fast, flat, native desktop app for [go-pretty-converter](https://github.com/sazardev/go-pretty-converter) — built with **Rust + GPUI Kit** for Linux, Windows, and macOS.

Write MDX, shape a print-ready book, and export **PDF**, **EPUB 3**, and **Kindle (MOBI/AZW3)** through the lightning-fast Go engine, with a reactive UI, in-app editor, quality diagnostics, export history with versioned artifacts, and fully customizable app + document themes.

> Product name: **Converter Studio** · binary: `converter-studio` · app id: `dev.sazardev.converter-studio`

## Status

This repository contains the working foundation of the full product:

- **GPUI desktop shell** (GPUI Kit 1.0.0, pinned): borderless flat design, `Paper` light and `Ink` dark themes, custom app-theme store with WCAG contrast checks, command shortcuts (`Ctrl/Cmd+S`).
- **Bilingual UI** (`English` / `Español`) with a typed, compile-time checked catalog and instant switching.
- **Projects**: open folders, scaffold new projects through the engine (`init --bare`), scan documents with engine-compatible ID/title fallbacks, create/save/delete (to `.pretty-converter/trash`) MDX files atomically.
- **In-app MDX editor**: GPUI Kit Tree-sitter editor with syntax highlighting (Markdown/MDX, YAML, code grammars), line numbers, folding, find/replace, multi-cursor, IME, incremental dirty tracking, diagnostics via `analyze --json`.
- **Conversion**: per-format engine orchestration (`build --format … --json`), live stage status + streamed logs, cancellation that kills the whole process tree, PDF quality audit warnings, theme picker, fast/network-fonts/AZW3 toggles.
- **History**: SQLite (`.pretty-converter/history.sqlite`) with WAL, numeric revisions, content-addressed artifacts (`artifacts/<sha256>.<ext>`), config snapshots, source manifests, warnings, pin/delete, config restore, retention pruning (10/30/100).
- **Engine bridge**: pinned `pretty-converter` sidecar (`v0.12.1`), no shell interpolation, no changes required in the core repo, contract tests against the real binary.
- **Quality gates**: `rustfmt`, `clippy -D warnings`, unit tests, engine contract tests, `typos`, `cargo-deny`, `cargo-audit`, pre-commit and pre-push hooks, 3-OS CI, release workflow scaffold, tuned Cargo profiles.
- **Atomic design + modular architecture**: `ui/{atoms,molecules,organisms}` and `app/{shell,welcome,documents,convert,history,themes,settings,actions}`; validated on real Linux/Wayland — see [`docs/DESIGN_AUDIT.md`](docs/DESIGN_AUDIT.md).

The remaining full-product work is tracked in [`docs/ROADMAP.md`](docs/ROADMAP.md) — no feature is treated as "MVP throwaway"; milestones are build order.

## Requirements

- **Rust 1.100.1** — pinned in [`rust-toolchain.toml`](rust-toolchain.toml). GPUI 0.3 uses a standard-library API stabilized in 1.100.
- **Go 1.26+** — only to build the pinned `pretty-converter` sidecar from the sibling checkout or module proxy.
- **Linux build deps**: `clang`, `pkg-config`, `libxkbcommon-dev`, `libxkbcommon-x11-dev`, `libwayland-dev`, `libfontconfig-dev`, `libfreetype6-dev`, `libxcb1-dev`, `libxcb-xkb-dev`.
- **Chrome/Chromium** and **Calibre** are detected by the engine itself (Chrome is optional and auto-downloaded; Calibre is only needed for Kindle output).

## Quick start

```bash
git clone https://github.com/sazardev/converter-studio
cd converter-studio
./scripts/install-hooks.sh
make engine     # builds pinned v0.12.1 into target/engine/pretty-converter
make test       # unit + contract tests
make run        # opens Converter Studio
```

If your core checkout lives elsewhere:

```bash
ENGINE_CORE_DIR=/path/to/go-pretty-converter make engine
# or point the app at any binary:
PRETTY_CONVERTER_BIN=/path/to/pretty-converter cargo run -p cs-app
```

## Commands

| Command | Purpose |
| --- | --- |
| `make run` | Run the desktop app |
| `make test` | Build engine sidecar + run all tests |
| `make test-contract` | Contract tests against the pinned engine |
| `make lint` | `cargo fmt --check` + `cargo clippy -D warnings` + `typos` |
| `make audit` / `make deny` | RustSec vulnerability audit / license + advisory + ban check |
| `make check` / `make verify` | Everything above |
| `make hooks` | Point git at `.githooks` |
| `make build-release` | Optimized thin-LTO release binary |

### Hooks

- **pre-commit** (`scripts/pre-commit.sh`): `cargo fmt --check`, `typos`, `cargo clippy --workspace --all-targets -- -D warnings`.
- **pre-push** (`scripts/pre-push.sh`): pre-commit gate + build pinned engine + `cargo test --workspace` + `cargo deny check` + `cargo audit`.
- Hooks are committed in `.githooks/`; enable them once with `./scripts/install-hooks.sh`.

## Screenshots (real Linux build)

| Welcome | Documents | Themes |
| --- | --- | --- |
| ![Welcome](docs/screenshots/welcome-light.png) | ![Documents](docs/screenshots/documents-light.png) | ![Themes](docs/screenshots/themes-light.png) |

More: `docs/screenshots/` (Convert, History, Settings, Ink dark theme in Spanish) and the full
findings/fixes log in [`docs/DESIGN_AUDIT.md`](docs/DESIGN_AUDIT.md).

## Architecture

```
crates/
  cs-i18n/    Typed i18n catalog (en/es), locale detection, formatting helpers
  cs-domain/  Config model (preserves unknown YAML keys), frontmatter parser/updater,
              project CRUD, atomic writes, SQLite history + content-addressed artifacts, settings
  cs-engine/  Sidecar discovery, process execution with streamed lines and process-tree cancel,
              typed JSON contracts, tolerant `check`/`theme list` parsers, builtin theme catalog
  cs-ui/      Flat design tokens, Paper/Ink app themes, custom theme store, WCAG contrast checks
  cs-app/
    ui/       Atomic design system: atoms (buttons, inputs, icons), molecules (fields,
              cards, notices, rows), organisms (sidebar, topbar, page surface)
    app/      State/constructor, controller actions, shell template, and one module per page
              (welcome, documents, convert, history, themes, settings)
    theme.rs  AppTheme → GPUI Kit theme mapping
    util.rs   Labels, local timestamps, OS open helper
scripts/      Engine build, hooks
.githooks/    pre-commit / pre-push
docs/         Roadmap, design audit, screenshots
```

### Engine integration (core untouched)

Converter Studio treats `pretty-converter` as a pinned sidecar binary:

- No FFI/cgo/Go plugin: process isolation, trivial cross-compilation, no crashes from Go/Chrome taking down the UI.
- No core modifications are required. The adapter uses the current CLI contracts: `build --json`, `analyze --json`, `format --json`, `init --json`, `theme list/show/new/add`, `check --no-color`, `version`.
- Multi-format builds are orchestrated as one engine invocation per format, giving real per-format lifecycle, duration, warnings, retry, and cancellation boundaries.
- Argument vectors are passed directly to `Command` (never through a shell). Cancellation uses process groups on Unix and `taskkill /T /F` on Windows.
- Contract tests run against the real pinned binary and fail on version/description/JSON drift (`CI_REQUIRE_ENGINE=1` in CI).

### Performance & memory discipline

- Cargo profiles: dependencies optimized at `opt-level = 2` in dev for fluid UI; line-table-only debug info; release uses thin LTO, `codegen-units = 1`, `panic = "abort"`, stripped symbols; optional `dist` profile uses fat LTO.
- Only the Tree-sitter grammars actually needed are compiled (Markdown, YAML, Rust, Go, JS, Bash) instead of the tens-of-megabytes all-languages bundle.
- All I/O, SQLite, and process work runs on GPUI's background executor; render never blocks on disk or engine calls.
- Streamed engine logs are bounded (400 lines ring buffer); history artifacts are deduplicated by SHA-256; SQLite uses WAL + `synchronous=NORMAL`; writes are atomic (temp file + fsync + rename).
- GPUI entities hold only UI state; domain and engine crates are UI-free and independently testable.

### Design system

Strict flat language: **no shadows, no gradients, no decorative borders, no 3D**. Hierarchy comes from tonal surface steps, spacing, typography, and one accent. Keyboard focus uses an explicit accessible ring token; app themes are validated and checked for WCAG AA contrast on text surfaces (`AppTheme::contrast_issues`).

## Quality & supply chain

- Workspace lints: `unsafe_code = "forbid"`, `unused_must_use = "deny"`, `clippy::all/perf/suspicious`, `unwrap_used`/`expect_used` warnings (allowed in tests), `todo`/`dbg_macro` warnings.
- `cargo deny` covers advisories, licenses, wildcard bans, and registry sources. Six upstream unmaintained transitive crates from GPUI Kit 1.0.0 are documented and ignored in `deny.toml` with reasons; re-evaluate on every GPUI Kit bump.
- `typos` checks English prose/identifiers; the Spanish translation catalog is excluded and covered by key-parity/non-empty tests.
- CI runs lint, typos, supply chain, and tests on Linux, macOS, and Windows with the pinned engine built from Go 1.26.

## Documentation themes

Document themes are the engine's own 17 builtin themes (`default`, `minimal`, `modern`, `classic`, `corporate`, `dark`, `academic`, `editorial`, `sepia`, `terminal`, `blueprint`, `ivy`, `government`, `resume`, `legal`, `latex`, `gruvbox`) plus project/global `*.theme.yml` files. Descriptions and custom-theme discovery are verified against the engine in contract tests.

## License

MIT — see [LICENSE](LICENSE).
