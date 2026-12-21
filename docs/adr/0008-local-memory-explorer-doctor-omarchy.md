# 0008 — Local memory, custom explorer/adoption, workspace Doctor, Omarchy inheritance

- Status: Accepted
- Date: 2026-12-20

## Context

Writers lose context when the app forgets the open notebook/chapter, and unsaved edits could be lost
if the process exits before autosave. Opening projects depended on typing raw paths. Non-project
folders holding Markdown documents couldn't be adopted without manual YAML work. Environment and
project health issues (missing config/source, broken document IDs, stale path overrides, missing
Omarchy theme) had no focused diagnosis/adjustment surface. On Omarchy desktops users expect apps to
follow the active UI theme without flattening light/dark readability.

## Decision

- **Local memory** lives in `cs-domain::memory::Session` persisted atomically to platform config
  `session.json` (`last_project`, relative `last_document`, `last_view`, `last_settings_page`,
  `show_overview`, `last_explorer_dir`); corrupt files are backed up and reset. On launch without a
  CLI argument the app reopens the remembered notebook/view/chapter; switching notebooks flushes
  pending edits first.
- **Draft journal** lives in `cs-domain::drafts::DraftStore` under
  `.pretty-converter/drafts/<sha256(relative document)>.draft.json` (composed source + timestamp).
  Edits write after 320 ms; opening a chapter with a differing draft restores it with a recovery
  notice; matching saves clear the draft. Paths outside the project root are rejected.
- **Custom explorer + adoption**: `cs-app/app/explorer.rs` renders a flat modal (Open/New/Import)
  with background folder listing (`list_directory`) and `.occlude()`d panel. Pure logic in
  `cs-domain::adopt`: bounded deterministic recursive document scan; `adopt_folder` adds
  `source: .` config in place without moving files (never overwriting an existing config);
  `import_into_new_project` copies documents into a fresh sibling `<folder>-notebook[-N]` with
  `source: book`, cleaning up its newly created target on failure.
- **Workspace Doctor**: `cs-domain::doctor` produces severity-ordered `Finding`s from settings,
  engine availability, theme/Omarchy availability and project files; `apply_fix`/`apply_fixes` apply
  safe, idempotent adjustments (create config/source dir, repair invalid/duplicate IDs preserving
  bodies/extra keys, discard drafts, clear missing path overrides, clean missing recents, reset
  invalid app theme to Paper, redetect engine no-op). The app runs checks/fixes in background,
  reloads project/documents/chapter frontmatter, saves settings, re-runs engine detection and
  re-diagnoses.
- **Omarchy theme inheritance** in `cs-ui::omarchy`: reserved `omarchy` theme slot, parsed from the
  flat Omarchy `colors.toml` under `$XDG_STATE_HOME/omarchy/current/theme/colors.toml` or legacy
  `~/.config/omarchy/current/theme/colors.toml` using a small dedicated parser (no new TOML
  dependency). The palette is adapted into all 17 flat tokens for dark and light themes with tonal
  blending and automatic contrast enforcement. `ThemeStore::list_all` exposes it as a live card;
  Settings › Appearance persists selection, shows detected status/path, offers Reload theme, and a
  background watcher polls the colors file while selected to re-apply changes live. Missing Omarchy
  uses a Paper-shaped fallback and reports not detected (Doctor offers resetting to Paper).
- Overlay panels (palette, explorer) occlude pointer events on their surfaces so backdrop click
  handlers never intercept clicks inside the panel.

## Consequences

- All new persistence uses atomic writes and remains inside platform config / project metadata;
  `.pretty-converter/drafts/` is cleared by successful saves and by Doctor's Discard drafts fix.
- Session/draft tests are isolated with temp dirs; Omarchy detection uses explicit state/config roots
  in tests (no dependency on the host's active theme).
- `cs-ui` depends on `directories` for platform state/config roots; reserved theme ids (`paper`,
  `ink`, `omarchy`) cannot be shadowed by custom themes.
- Explorer/adoption logic stays UI-free testable in `cs-domain`; UI actions only orchestrate
  background tasks. Doctor fixes never rewrite document bodies, only frontmatter IDs (or prepend
  frontmatter for colliding auto-ID documents), and report unfixable parse errors for manual repair.
- Engine sidecar remains untouched; Omarchy inheritance is opt-in via the reserved theme slot.

## Alternatives considered

- OS-native folder picker: platform-specific, hard to test, and lacks notebook badges/import modes.
- Adding a full TOML crate to cs-ui: unnecessary for Omarchy's flat `key = "value"` colors subset.
- Copying Omarchy terminal colors verbatim: fails AA contrast and produces poor light themes.
- Auto-saving recovery drafts immediately on open: silently rewrites files without user intent;
  restoring into the editor as unsaved state keeps user control.
