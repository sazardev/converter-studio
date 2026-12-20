# Changelog

All notable changes to Converter Studio are documented here. Format follows Keep a Changelog and
SemVer.

## [Unreleased]

## [0.2.0] - 2026-12-20

### Added

- Initial workspace: `cs-i18n`, `cs-domain`, `cs-engine`, `cs-ui`, `cs-app`.
- GPUI Kit 1.0.0 desktop shell with flat Paper/Ink themes, custom app-theme store, WCAG contrast
  checks, and EN/ES typed localization.
- Project open/create (via engine `init --bare`), document scan ordered by `[X.Y.Z]`, MDX editor with
  Tree-sitter highlighting, create/save/delete-to-trash, diagnostics via `analyze --json`.
- Pinned `pretty-converter` sidecar (`v0.12.1`): per-format PDF/EPUB/Kindle orchestration with
  streamed logs, process-tree cancellation, JSON contracts, and contract tests.
- SQLite export history with content-addressed artifacts, config snapshots, source manifests,
  pin/delete, config restore, and retention pruning.
- Quality gates: rustfmt, clippy, unit + contract tests, typos, cargo-deny, cargo-audit, pre-commit
  and pre-push hooks, 3-OS CI, release workflow scaffold, tuned Cargo profiles.
- Refactored `cs-app` into atomic design layers (`ui/atoms`, `ui/molecules`, `ui/organisms`) plus a
  shell template and one module per page/controller; verified on real Hyprland/Wayland with
  screenshots and `docs/DESIGN_AUDIT.md`. Fixed placeholder localization sync, local timestamps,
  labelled diagnostics, equal-width format cards, and WCAG AA faint-text contrast.
