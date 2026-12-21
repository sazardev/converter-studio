# Converter Studio

A fast, flat, native desktop app for [go-pretty-converter](https://github.com/sazardev/go-pretty-converter) — built with **Rust + GPUI Kit** for Linux, Windows, and macOS.

A calm, minimal Notion/Zed-adapted writer workspace: create a book chapter by chapter from a
collapsible drawer, write in a live block editor with `/` commands and automatic Markdown shortcuts,
and export **PDF**, **EPUB 3**, and **Kindle (MOBI/AZW3)** through the lightning-fast Go engine —
with quality diagnostics, export history with versioned artifacts, and fully customizable app +
document themes.

> Product name: **Converter Studio** · binary: `converter-studio` · app id: `dev.sazardev.converter-studio`

## Status

This repository contains the working foundation of the full product:

- **GPUI desktop shell** (GPUI Kit 1.0.0, pinned): minimal frameless layout with a collapsible workspace drawer (persisted), no persistent appbar, floating drawer/search controls and centered page surfaces; `Paper` light, `Ink` dark and a reserved **Omarchy** theme mode that inherits the live Omarchy desktop palette (adapted for light/dark with WCAG contrast and live change watching), custom app-theme store with WCAG contrast checks, command shortcuts (`Ctrl/Cmd+S`, `Ctrl/Cmd+Shift+P`).
- **Bilingual UI** (`English` / `Español`) with a typed, compile-time checked catalog and instant switching.
- **Projects**: open folders, scaffold new projects through the engine (`init --bare`), scan documents with engine-compatible ID/title fallbacks, create/save/delete (to `.pretty-converter/trash`) MDX files atomically.
- **Custom file explorer & folder adoption**: flat modal with **Open / New / Import** tabs, typed path bar (`~` + Enter), Up/Home shortcuts, child-folder list with notebook badges and current-folder summary (notebook detection + bounded doc count). Import turns a folder of `.md`/`.mdx`/`.txt` documents into a notebook either **in place** (`source: .`, no files moved) or by **copying** them into a fresh sibling `<folder>-notebook` project. Available from Welcome Home and the workspace switcher/palette.
- **Local memory & recovery**: session memory (`session.json`) reopens the last notebook, view, chapter, settings page and explorer folder on launch; pending edits are journaled to `.pretty-converter/drafts/` after 320 ms and auto-recovered with a visible notice if the app closes before saving. Switching notebooks flushes pending edits first.
- **Workspace Doctor**: dedicated page that diagnoses engine availability, stale path overrides, missing recent notebooks, missing Omarchy/app theme, notebook config/source, empty notebooks, malformed frontmatter, invalid/duplicate document IDs and pending drafts, with per-finding **Adjust** and **Adjust all** safe fixes (create config/source dir, renumber IDs preserving content, clear overrides, clean recents, discard drafts, reset theme, redetect engine) and re-checks afterwards.
- **Notebook & chapters**: drawer workspace switcher, workspace navigation, chapter page tree with `+` and status dots; compact **Notebook** page with book stats, thin progress line, chapter rows with tinted status pills (Draft / In progress / Done), reorder arrows and an inline template composer (Blank, Chapter, Essay, Study notes, Blog post, Tutorial — EN/ES).
- **Live Notion-style block editor**: headings, paragraphs, bullet/numbered list items, quotes, fenced code blocks, tinted `<Warning>` / `<DeepDive>` / `<Axiom>` callouts and dividers are edited in place with rich typography — no Split/Preview modes, no raw source view and no formatting toolbar. The page title is the chapter title (a duplicate leading H1 is hidden but preserved), click-to-rename updates frontmatter + Markdown heading, and status/meta live as compact property rows. Type `/` for the filterable block menu (Text, Heading 1–3, Bullet, Numbered, Quote, Code, Callout, Divider), use Markdown shortcuts (`# `, `- `, `1. `, `> `, ` ``` `, `---`) and inline autoformat (`**bold**`, `*italic*`, `` `code` ``, `[label](url)`); hover any block for `+` / delete controls. Autosave (900 ms) and save-on-switch protect edits; diagnostics come from `analyze --json`.
- **Command palette**: Zed/Notion-style overlay (`Ctrl/Cmd+Shift+P` or floating search icon) for navigation (including Doctor), new chapter/notebook, import folder, save/analyze, sidebar toggle, language/notebook switch, settings pages and selection formatting (Bold/Italic/Inline code). Enter runs the first match; Esc or backdrop closes.
- **Focused settings pages**: dedicated sub-pages with their own compact navigation — General (language), Appearance (Paper/Ink/Omarchy/custom app themes, live Omarchy detection status + Reload theme, duplicate/delete), Editor (autosave, text size), Engine (engine/Chrome/Calibre paths, detection, status), History retention and About. App appearance lives only here.
- **Minimal remaining pages**: Convert (compact format tiles, a theme row that jumps to document Themes, short options, collapsible engine output and compact outcomes), History (compact master-detail revision panel with collapsible warnings and artifact rows) and Themes (clean document-theme gallery).
- **Conversion**: per-format engine orchestration (`build --format … --json`), live stage status + streamed logs, cancellation that kills the whole process tree, PDF quality audit warnings, theme picker, fast/network-fonts/AZW3 toggles.
- **History**: SQLite (`.pretty-converter/history.sqlite`) with WAL, numeric revisions, content-addressed artifacts (`artifacts/<sha256>.<ext>`), config snapshots, source manifests, warnings, pin/delete, config restore, retention pruning (10/30/100).
- **Engine bridge**: pinned `pretty-converter` sidecar (`v0.12.1`), no shell interpolation, no changes required in the core repo, contract tests against the real binary.
- **Windows installer**: flat Paper-branded per-user MSI (WiX Toolset v3) that bundles `converter-studio.exe`, the pinned engine under `engine\`, the MIT license and a Start Menu shortcut, with install-folder choice, launch-on-finish and a statically linked MSVC runtime (no VC++ redistributable or Rust/Go toolchain needed).
- **Quality gates**: `rustfmt`, `clippy -D warnings`, unit tests, engine contract tests, `typos`, `cargo-deny`, `cargo-audit`, pre-commit and pre-push hooks, 3-OS CI, release workflow scaffold, tuned Cargo profiles.
- **Atomic design + modular architecture**: `ui/{atoms,molecules,organisms}` and `app/{shell,welcome,documents,notebook,editor,block_editor,palette,explorer,doctor,convert,history,themes,settings,actions}`; validated on real Linux/Wayland — see [`docs/DESIGN_AUDIT.md`](docs/DESIGN_AUDIT.md).
The remaining full-product work is tracked in [`docs/ROADMAP.md`](docs/ROADMAP.md) — no feature is treated as "MVP throwaway"; milestones are build order.

## Requirements

- **Rust 1.100.1** — pinned in [`rust-toolchain.toml`](rust-toolchain.toml). GPUI 0.3 uses a standard-library API stabilized in 1.100.
- **Go 1.26+** — only to build the pinned `pretty-converter` sidecar from the sibling checkout or module proxy.
- **Linux build deps**: `clang`, `pkg-config`, `libxkbcommon-dev`, `libxkbcommon-x11-dev`, `libwayland-dev`, `libfontconfig-dev`, `libfreetype6-dev`, `libxcb1-dev`, `libxcb-xkb-dev`.
- **Chrome/Chromium** and **Calibre** are detected by the engine itself (Chrome is optional and auto-downloaded; Calibre is only needed for Kindle output).

## Install on Windows

Download the latest `converter-studio-windows-x86_64.msi` from
[Releases](https://github.com/sazardev/converter-studio/releases/latest) and run it. The MSI is a
per-user install (no administrator prompt), defaults to `%LocalAppData%\Programs\Converter Studio`,
adds a Start Menu shortcut, offers to launch the app on finish, and can be updated or removed from
**Settings › Apps** (or **Add or remove programs**).

Everything required at runtime is included: the Rust `converter-studio.exe`, the pinned
`pretty-converter` sidecar in `engine\`, and a statically linked MSVC C runtime (no VC++
redistributable). No Rust or Go toolchain is required. Headless Chrome for PDF output is downloaded
automatically by the engine on first use; Calibre is only needed for Kindle (MOBI/AZW3) exports.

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

### Windows MSI

The release workflow builds the MSI on `windows-latest` after the portable zip. Locally on Windows
(Git Bash) with [WiX Toolset v3.14.1](https://github.com/wixtoolset/wix3/releases/tag/wix3141rtm)
on `PATH` or `WIX_BIN_DIR` pointing at its extracted binaries:

```bash
cargo build -p cs-app --release --target x86_64-pc-windows-msvc
ENGINE_GOOS=windows ENGINE_GOARCH=amd64 ./scripts/build-engine.sh
./scripts/build-windows-msi.sh   # -> dist/Converter-Studio-<version>-x64.msi
```

### Hooks

- **pre-commit** (`scripts/pre-commit.sh`): `cargo fmt --check`, `typos`, `cargo clippy --workspace --all-targets -- -D warnings`.
- **pre-push** (`scripts/pre-push.sh`): pre-commit gate + build pinned engine + `cargo test --workspace` + `cargo deny check` + `cargo audit`.
- Hooks are committed in `.githooks/`; enable them once with `./scripts/install-hooks.sh`.

## Screenshots (real Linux build)

| Welcome | Custom explorer — New | Import folder — copy | Command palette |
| --- | --- | --- | --- |
| ![Welcome](docs/screenshots/welcome-light.png) | ![Explorer New](docs/screenshots/explorer-new-light.png) | ![Import folder](docs/screenshots/explorer-import-light.png) | ![Palette](docs/screenshots/palette-light.png) |

| Notebook overview | Live block editor | Editor — Omarchy dark (ES) | Workspace Doctor |
| --- | --- | --- | --- |
| ![Notebook overview](docs/screenshots/overview-light.png) | ![Live editor](docs/screenshots/documents-light.png) | ![Editor dark ES](docs/screenshots/documents-dark-es.png) | ![Doctor](docs/screenshots/doctor-light.png) |

| Convert | History | Themes (Paper) | Themes — Omarchy (ES) |
| --- | --- | --- | --- |
| ![Convert](docs/screenshots/convert-light.png) | ![History](docs/screenshots/history-light.png) | ![Themes](docs/screenshots/themes-light.png) | ![Themes dark](docs/screenshots/themes-dark-es.png) |

| Settings (General) | Settings (Appearance) | Settings (Engine) | Omarchy — inherited dark |
| --- | --- | --- | --- |
| ![Settings](docs/screenshots/settings-light.png) | ![Appearance](docs/screenshots/settings-appearance-light.png) | ![Engine](docs/screenshots/settings-engine-light.png) | ![Omarchy dark](docs/screenshots/omarchy-dark.png) |

More: `docs/screenshots/` (Omarchy light — Catppuccin Latte, dark Notebook/Overview ES, Editor settings and
dark Appearance settings) and the full findings/fixes log in
[`docs/DESIGN_AUDIT.md`](docs/DESIGN_AUDIT.md).

## Documentation

- [`SPEC.md`](SPEC.md) — functional/non-functional spec, data formats, engine CLI surface.
- [`STACK.md`](STACK.md) — toolchains, crate boundaries, commands, CI, supply-chain, env vars.
- [`DESIGN.md`](DESIGN.md) — visual language, tokens, atomic design, interaction and a11y rules.
- [`docs/ROADMAP.md`](docs/ROADMAP.md) — build order and remaining product work.
- [`docs/DESIGN_AUDIT.md`](docs/DESIGN_AUDIT.md) — real Linux validation and screenshots.
- [`docs/adr/`](docs/adr/README.md) — architecture decision records.
- [`docs/AGENT_RAILS.md`](docs/AGENT_RAILS.md) — agent guardrails and agentic security model.
- [`SECURITY.md`](SECURITY.md) — trust model, process boundary, supply chain, reporting.

## Architecture

```
crates/
  cs-i18n/    Typed i18n catalog (en/es), locale detection, formatting helpers
  cs-domain/  Config model (preserves unknown YAML keys), frontmatter parser/updater,
              project CRUD/chapter moves, editable Markdown blocks (parse/serialize/autoformat),
              templates, notebook stats, atomic writes, SQLite history + artifacts, settings,
              local memory session, draft journal, folder adoption/import, workspace doctor checks/fixes
  cs-engine/  Sidecar discovery, process execution with streamed lines and process-tree cancel,
              typed JSON contracts, tolerant `check`/`theme list` parsers, builtin theme catalog
  cs-ui/      Flat design tokens, Paper/Ink app themes, Omarchy colors.toml inheritance and
              light/dark adaptation, custom theme store, WCAG contrast checks
  cs-app/
    ui/       Atomic design system: atoms (buttons, segmented options, switch, inputs, tiles),
              molecules (page title, fields, settings rows, tinted notices, status pills, progress bar),
              organisms (collapsible drawer, centered page surface)
    app/      State/constructor, controller actions, shell template, and focused modules:
              welcome, documents, notebook overview, live editor, block_editor entity,
              command palette, custom explorer modal, workspace doctor, convert, history,
              themes, settings sub-pages
    build.rs  Windows icon + version resources (winresource)
    theme.rs  AppTheme → GPUI Kit theme mapping + flat tint helpers
    util.rs   Platform UI/mono font helpers, labels, local timestamps, OS open helper
assets/branding/  Flat app icon source SVG, 512 px PNG, multi-size ICO
installer/windows/ WiX MSI definition, branded banner/dialog bitmaps, license RTF
scripts/      Engine build, Windows MSI build, hooks
.githooks/    pre-commit / pre-push
docs/         Roadmap, design audit, ADRs, agent rails, screenshots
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

Notion/Zed-adapted, strictly flat language: **no shadows, no gradients, no decorative borders, no 3D**. Content pages sit on the light `surface`, while the collapsible drawer and tonal blocks use `canvas`; soft tinted pills, callouts and selected rows are opaque blends derived from the active Paper/Ink palette. There is no persistent appbar — the content owns the screen, with only a floating drawer toggle and search/command trigger at the top-left. Linux uses Noto Sans for real regular/medium/semibold/bold/italic faces; macOS and Windows keep the system UI font. Keyboard focus uses an explicit accessible ring token; app themes are validated and checked for WCAG AA contrast on text surfaces (`AppTheme::contrast_issues`).

## Quality & supply chain

- Workspace lints: `unsafe_code = "forbid"`, `unused_must_use = "deny"`, `clippy::all/perf/suspicious`, `unwrap_used`/`expect_used` warnings (allowed in tests), `todo`/`dbg_macro` warnings.
- `cargo deny` covers advisories, licenses, wildcard bans, and registry sources. Six upstream unmaintained transitive crates from GPUI Kit 1.0.0 are documented and ignored in `deny.toml` with reasons; re-evaluate on every GPUI Kit bump.
- `typos` checks English prose/identifiers; the Spanish translation catalog is excluded and covered by key-parity/non-empty tests.
- CI runs lint, typos, supply chain, and tests on Linux, macOS, and Windows with the pinned engine built from Go 1.26.
- Release tags publish Linux/macOS `.tar.gz`, Windows `.zip`, and the checksum-verified WiX-built `converter-studio-windows-x86_64.msi` with the bundled sidecar.

## Documentation themes

Document themes are the engine's own 17 builtin themes (`default`, `minimal`, `modern`, `classic`, `corporate`, `dark`, `academic`, `editorial`, `sepia`, `terminal`, `blueprint`, `ivy`, `government`, `resume`, `legal`, `latex`, `gruvbox`) plus project/global `*.theme.yml` files. Descriptions and custom-theme discovery are verified against the engine in contract tests.

## License

MIT — see [LICENSE](LICENSE).
