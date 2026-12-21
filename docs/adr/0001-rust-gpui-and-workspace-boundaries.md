# 0001 — Rust + GPUI Kit desktop app with layered workspace crates

- Status: Accepted
- Date: 2026-12-20

## Context

Converter Studio must be a fast native desktop product for Linux, Windows, and macOS with an
in-app syntax-highlighting MDX editor, reactive UI, and strong testability. The UI toolkit is
GPUI Kit 1.0.0 (GPUI 0.3), which requires Rust 1.100.1. Logic must be testable without launching a
window, and `unsafe` is undesirable in the product.

## Decision

Use a Rust 2024 Cargo workspace with one dependency direction:

`cs-app → {cs-ui, cs-engine, cs-domain, cs-i18n}` (plus `cs-ui`/`cs-engine` → `cs-domain`).

- `cs-i18n`: UI-free localization catalog and formatting.
- `cs-domain`: UI-free models and side effects (`Config`, frontmatter, `Project`, settings,
  SQLite history, markdown/toolbar logic, templates).
- `cs-engine`: UI-free sidecar adapter, process runner, CLI types/parsers.
- `cs-ui`: flat design tokens, app themes, theme store, contrast checks.
- `cs-app`: the only GPUI window/UI crate; atomic design widgets plus `app` state/actions/pages.

Pin the toolchain in `rust-toolchain.toml` (1.100.1) and keep business logic out of render code.

## Consequences

- Domain/engine/UI crates compile and test fast without GPUI window setup.
- GPUI Kit APIs are isolated to `cs-app` (except theme mapping there); upgrades concentrate risk in
  one crate and require reviewing pinned advisories (ADR-0006).
- Contributors must not leak filesystem/SQLite/engine work into `cs-app` render code or add
  non-UI dependencies to lower crates without need.

## Alternatives considered

- Single monolithic crate: faster to start, but couples UI and logic and makes tests fragile.
- Electron/web UI: heavier footprint and weaker native performance, contrary to product direction.
- Other Rust GUI kits: GPUI Kit was chosen for editor/Tree-sitter support and flat styling control.
