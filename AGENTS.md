# AGENTS.md

## Overview

Converter Studio is a native Rust + GPUI desktop app (Linux, Windows, macOS) wrapping the
`go-pretty-converter` Go CLI sidecar. The core repository is the single source of truth for MDX
parsing, validation, PDF/EPUB/Kindle generation, engine themes, and quality audits. This repository
owns the desktop product: UI, editor, projects, export history, app themes, i18n, packaging.

Product decisions already agreed:
- Repo/app name: `converter-studio`, display "Converter Studio".
- Core is **not modified for now**; the adapter uses the current CLI (`build --json`, `analyze
  --json`, `format --json`, `init --json`, `theme list/show/new/add`, `check --no-color`, `version`).
- Full product, not a throwaway MVP. Build order lives in `docs/ROADMAP.md`.
- Editor with syntax highlighting is a first-class requirement from day one.
- UI is bilingual English/Spanish from the start, ready for more languages.
- Visual language: flat, no shadows, no gradients, no decorative borders, no 3D.
- Quality gates: pre-commit, pre-push, formatter, linter, analyzer, supply-chain checks.

## Commands

```bash
make engine          # build pinned engine (ENGINE_VERSION) into target/engine
make test            # engine + cargo test --workspace (includes contract tests)
make test-contract   # contract tests against the real binary
make lint            # fmt check + clippy -D warnings + typos
make fmt             # rustfmt
make audit           # cargo audit
make deny            # cargo deny check
make check           # lint + test + audit + deny
make hooks           # install .githooks (core.hooksPath)
make run             # run the app
make build-release   # thin-LTO release build
```

- Toolchain pinned by `rust-toolchain.toml` (Rust 1.100.1; GPUI 0.3 needs it).
- Hooks live in `.githooks/` and call `scripts/pre-commit.sh` / `scripts/pre-push.sh`.
- Never commit/push unless the user asks in that session. Never `--force`, `--no-verify`, or
  `reset --hard`.
- Lockfile (`Cargo.lock`) is committed for the app; regenerate with Cargo only, never hand-edit.

## Architecture

```
crates/cs-i18n    Typed catalog (Key enum + en/es via macro), Locale, t(), t_args(), byte/duration formatting
crates/cs-domain  Config (YAML, preserves unknown keys), frontmatter/id rules mirroring engine mdx/,
                  Project CRUD, atomic_write, SQLite HistoryStore, content-addressed artifacts, Settings
crates/cs-engine  Engine discovery, process runner (no shell, streamed lines, process-tree cancel),
                  typed CLI JSON contracts, parse.rs for check/theme list, themes.rs builtin catalog
crates/cs-ui      AppTheme/AppColors tokens, Paper/Ink builtins, ThemeStore custom themes, WCAG checks
crates/cs-app     main.rs bootstrap + theme.rs mapping + util.rs helpers
                  ui/{atoms,molecules,organisms}.rs (atomic design system)
                  app/mod.rs (state + constructor), app/actions.rs (controller actions),
                  app/shell.rs (template), app/{welcome,documents,convert,history,themes,settings}.rs (pages)
```

### Rules for changes

- Keep domain/engine/UI logic out of `cs-app` render code. Put testable logic in domain/engine/ui.
- Follow atomic design in `cs-app`: `ui/atoms.rs` (single visual controls only), `ui/molecules.rs`
  (small composites), `ui/organisms.rs` (shell blocks and slots), `app/shell.rs` (template), and
  `app/<page>.rs` (pages). Business actions belong in `app/actions.rs`, never in page render code.
- All UI strings go through `cs_i18n::Key`; add both `en` and `es` variants. Never hardcode
  user-visible text in `cs-app`.
- Respect the flat design rules. If a new visual need appears, use tonal surface steps, spacing,
  typography, or the single accent — no shadow/gradient/border/3D. Keep focus rings accessible.
- All blocking work (filesystem, SQLite, engine processes) must run via `cx.background_spawn` or a
  worker thread; `render` must never block. Bound UI collections (logs are capped at 400 lines).
- Engine invocation: pass `OsString` args directly; never invoke a shell. Cancellation must kill the
  full process tree. Do not add global generic flags to CLI calls without contract fixtures.
- Engine output parsing lives in `cs-engine` with unit tests using real-output fixtures and contract
  tests against `ENGINE_VERSION`. Update `ENGINE_VERSION` and contract tests together when bumping.
- Atomic writes (`cs_domain::atomic_write`) for config, documents, settings, themes, artifacts.
- Frontmatter rewrite must preserve body text and unknown frontmatter keys (`Frontmatter::extra`).
- Paths touched by project document operations must stay inside the configured source directory.
- Themes: custom app theme names are slugs; builtin names cannot be shadowed; text tokens must keep
  WCAG AA contrast (`AppTheme::contrast_issues` tests enforce builtins).
- Keep dependencies lean; avoid pulling all Tree-sitter grammars or extra UI kits. Pin `gpui-kit`
  exactly (`=1.0.0`). No `unsafe` (`unsafe_code = "forbid"`); no `.unwrap()`/`.expect()` outside tests
  (`clippy::unwrap_used`/`expect_used`).
- Unmaintained transitive advisories from GPUI are documented in `deny.toml`; review on every
  `gpui-kit` update. Never add ignores without a reason.

## Known caveats

- `pretty-converter check` and `theme list` are human-readable; parsers strip ANSI and are pinned by
  contract tests. `build --json` returns only the final JSON, which is why conversion is split per
  format for observable progress.
- App history stores config snapshot + source manifest + artifacts; full source snapshots for exact
  historical re-export are still on the roadmap.
- `theme list` descriptions are verified against `themes.rs`; swatch colors are curated preview hints,
  not a live CSS parse.
