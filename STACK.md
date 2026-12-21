# Stack — Converter Studio

Technical stack, workspace layout, and operational facts. For product behavior see
[`SPEC.md`](SPEC.md); for visual rules see [`DESIGN.md`](DESIGN.md); for decision history see
[`docs/adr/`](docs/adr/README.md).

## Languages & toolchains

| Layer | Stack | Pinned by |
| --- | --- | --- |
| Desktop app | Rust 1.100, edition 2024, GPUI Kit `=1.0.0` (GPUI 0.3) | `rust-toolchain.toml`, `Cargo.toml` |
| Engine sidecar | Go 1.26+ building `pretty-converter` `v0.12.1` | `ENGINE_VERSION`, `scripts/build-engine.sh` |
| Local persistence | SQLite via `rusqlite` (bundled), JSON, YAML | `Cargo.toml` |
| Windows installer | WiX Toolset v3.14.1 (`candle`/`light`), MSVC static CRT | checksum-verified zip in `release.yml`, `.cargo/config.toml` |
| Scripts/hooks | Bash / PowerShell (release tool bootstrap) | CI `bash -n` + `shellcheck` |

Linux build dependencies: `clang`, `pkg-config`, `libxkbcommon-dev`, `libxkbcommon-x11-dev`,
`libwayland-dev`, `libfontconfig-dev`, `libfreetype6-dev`, `libxcb1-dev`, `libxcb-xkb-dev`.
Chrome/Chromium and Calibre are engine-detected, never bundled.

## Workspace crates

```
crates/
  cs-i18n     Typed EN/ES catalog (Key enum via macro), Locale detection, t/t_args, formatting
  cs-domain   UI-free core: Config YAML (unknown-key preserving), frontmatter/IDs, Project CRUD
              + path safety, atomic writes, SQLite HistoryStore, artifact store, Settings,
              editable blocks (parse/serialize/inline styles/autoformat), markdown_edit legacy ops,
              markdown_render, notebook view, chapter templates, local session memory
              (`memory.rs`), draft journal (`drafts.rs`), folder adoption/import (`adopt.rs`),
              workspace doctor checks/fixes (`doctor.rs`)
  cs-engine   UI-free sidecar adapter: discovery, no-shell process runner + process-tree cancel,
              typed CLI JSON contracts, tolerant check/theme-list parsers, builtin theme catalog
  cs-ui       Flat design tokens, AppTheme/AppColors (Paper/Ink), reserved Omarchy inheritance
              (`omarchy.rs`: colors.toml parser, light/dark contrast-adaptive palette, detection),
              ThemeStore, WCAG AA checks
  cs-app      GPUI binary: main bootstrap, atomic-design widgets, app state/actions/pages
```

Dependency direction: `cs-app → {cs-ui, cs-engine, cs-domain, cs-i18n}`; domain/engine/ui are
UI-free and unit-testable; only `cs-app` depends on `gpui-kit` UI APIs. `cs-ui` depends on
`cs-domain` for `atomic_write` and platform helpers and on `directories` for Omarchy state/config
roots; `cs-engine` depends on `cs-domain` for `Project`.

### `cs-app` layout

- `src/main.rs` — window/theme/keybinding bootstrap (`app_id = dev.sazardev.converter-studio`).
- `src/ui/{atoms,molecules,organisms}.rs` — atomic design system (no business logic).
- `src/app/{mod,actions,shell,<page>}.rs` — state/constructor, controller actions, shell template,
  and focused modules per page/feature (welcome, documents, notebook, editor, block_editor,
  palette, explorer, doctor, convert, history, themes, settings).
- `src/{theme,util}.rs` — AppTheme → GPUI mapping and UI-safe helpers.
- `build.rs` — Windows-only embedding of the flat brand ICO and product version strings via
  `winresource` (declared under `[target.'cfg(windows)'.build-dependencies]`).

## Key dependencies

- `gpui-kit = "=1.0.0"` with the workspace-pinned component/editor feature set (Tree-sitter
  grammars retained for future rich-code needs; the live block editor itself is custom).
- `serde` / `serde_json` / `serde_yaml_ng`, `rusqlite` (bundled), `sha2`, `time`, `directories`,
  `tempfile` (tests/dev), and `winresource` (Windows build script only).
- Cargo profiles: dev deps at `opt-level = 2` with line-table debug info; release thin LTO,
  `codegen-units = 1`, `panic = "abort"`, stripped; optional `dist` profile with fat LTO.

## Commands

```bash
make engine          # build pinned engine into target/engine (see resolution order below)
make test            # engine + cargo test --workspace (unit + contract)
make test-contract   # cargo test -p cs-engine --test contract -- --nocapture
make lint            # fmt-check + clippy -D warnings + typos
make fmt             # cargo fmt --all
make audit           # cargo audit
make deny            # cargo deny check
make check           # lint + test + audit + deny (aliases: verify, ci)
make hooks           # install .githooks via core.hooksPath
make run             # cargo run -p cs-app
make build-release   # cargo build -p cs-app --release
./scripts/build-windows-msi.sh  # branded Windows MSI (WiX v3 candle/light; WIX_BIN_DIR or PATH)
```

Focused checks: `cargo test -p cs-domain <substring>`,
`cargo test -p cs-engine --test contract`.
`.cargo/config.toml` aliases: `cargo lint`, `cargo fmt-check`, `cargo check-all`, `cargo test-all`.

### Engine resolution & env vars

`scripts/build-engine.sh` resolution order:
1. `PRETTY_CONVERTER_BIN` pointing at an executable → reuse.
2. `ENGINE_CORE_DIR` (default `../go-pretty-converter`) containing `cmd/pretty-converter` → build
   from source with version ldflag.
3. `go install github.com/sazardev/go-pretty-converter/cmd/pretty-converter@v0.12.1`.

Runtime discovery (`cs_engine::Engine::discover`): explicit Settings override →
`PRETTY_CONVERTER_BIN` → bundled beside executable / `engine/` / macOS `Resources` →
dev `target/engine` → `PATH`.

`ENGINE_GOOS` / `ENGINE_GOARCH` cross-compile the sidecar for release packaging. Contract tests
skip silently when no engine is found; `CI_REQUIRE_ENGINE=1` turns skips into failures.

Windows MSI packaging (`scripts/build-windows-msi.sh`) reads `VERSION` (default: workspace
`Cargo.toml`), `APP_EXE`, `ENGINE_EXE`, `WIX_BIN_DIR`, `OUTPUT_DIR`, and `MSI_NAME`; it stages the
payload under `target/msi/`, composes `installer/windows/converter-studio.wxs` with the branded
bitmaps/license/icon, and runs `candle`/`light` to produce `dist/Converter-Studio-<version>-x64.msi`
or the release artifact name passed by CI. The MSI is per-user (`LocalAppData\Programs\Converter
Studio`) with a stable UpgradeCode, Start Menu shortcut, install-dir choice and launch-on-finish;
the sidecar is installed under `engine/` where `Engine::discover` already looks.

## Quality gates

- `scripts/pre-commit.sh`: `cargo fmt --all -- --check`, `typos`, `cargo clippy --workspace
  --all-targets -- -D warnings`.
- `scripts/pre-push.sh`: pre-commit + build engine + `cargo test --workspace` + `cargo deny check`
  + `cargo audit`.
- CI (`.github/workflows/ci.yml`): lint job (fmt, clippy, `bash -n`, `shellcheck`, typos),
  supply-chain job (deny + audit), 3-OS test matrix (Linux/macOS/Windows) with Go 1.26 engine
  build and `CI_REQUIRE_ENGINE=1`.
- Release workflow (`.github/workflows/release.yml`): tag/`workflow_dispatch`, per-target matrix,
  builds app + cross-compiled sidecar, bundles `engine/pretty-converter` and an archive; the
  Windows job also downloads checksum-verified WiX Toolset 3.14.1, builds
  `converter-studio-windows-x86_64.msi` via `scripts/build-windows-msi.sh`, and uploads it to the
  GitHub Release.

### Workspace lints & supply chain

- `unsafe_code = "forbid"`, `unused_must_use = "deny"`, `missing_debug_implementations = "warn"`.
- Clippy `all`/`perf`/`suspicious`; `unwrap_used`, `expect_used`, `dbg_macro`, `todo` are warnings.
  Tests may locally `#![allow(clippy::unwrap_used, clippy::expect_used)]`.
- `typos.toml` excludes `crates/cs-i18n/src/lib.rs` (Spanish copy) and lists project identifiers.
- `deny.toml`: advisories/licenses/bans/sources. Six GPUI Kit transitive unmaintained advisories
  are explicitly ignored with reasons; re-evaluate on every GPUI Kit bump.
- `rustfmt.toml`: edition 2024, max width 100, 4 spaces, Unix newlines.
- `clippy.toml`: `msrv = "1.100"`, `too-many-lines-threshold = 160`.

## Persistence locations

| Data | Location |
| --- | --- |
| User settings | platform config dir (`dev.sazardev.converter-studio`) / `settings.json` |
| Custom app themes | `<user config dir>/themes/<name>.theme.json` |
| Project config | `<project root>/go-pretty-converter.yml` |
| Project metadata | `<project root>/.pretty-converter/` (`history.sqlite`, `artifacts/`, `trash/`) |

`.pretty-converter/`, `target/`, `dist/`, `.env*`, `*.local.toml` are gitignored.

## Known toolchain quirks

- GPUI 0.3 needs Rust 1.100 APIs; do not lower `rust-version` or the toolchain pin.
- Keep `gpui-kit` exact (`=1.0.0`); its crate graph drives both lints/deny exceptions and grammars.
- `.cargo/config.toml` sets `git-fetch-with-cli = true`, incremental dev builds, and
  `-C target-feature=+crt-static` for `x86_64-pc-windows-msvc` so Windows releases need no VC++
  redistributable.
- CI uses `dtolnay/rust-toolchain@stable` but the repo pin file selects 1.100.1 locally; CI also
  installs explicit rustup targets in release.
- WiX Toolset v3 classic binaries only run on Windows; release builds pin the official 3.14.1 zip
  by SHA-256. `winresource` shells out to `rc.exe` from the Windows SDK in native Windows builds.
