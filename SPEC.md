# SPEC — Converter Studio

Functional and non-functional specification of the desktop product. This is the contract the
current code aims to satisfy; future items are marked and tracked in [`docs/ROADMAP.md`](docs/ROADMAP.md).
Engine behavior belongs to the external `go-pretty-converter` repository; this app adapts to its
current CLI without modifying it.

## 1. Scope

Converter Studio is a native desktop app (Linux, Windows, macOS) to author MDX books in a project
folder and export them to PDF, EPUB 3, and Kindle (MOBI/AZW3) via a pinned `pretty-converter`
sidecar. It owns UI, editor, project management, history, app themes, and i18n. It does not
reimplement MDX parsing, rendering, lint/audit rules, or engine document themes.

Out of scope for the pinned engine interaction (until the core changes): new engine flags without
contract fixtures, FFI/cgo embedding, core repo modifications.

## 2. Users & primary flows

1. **Choose a workspace** — Welcome Home shows recent notebooks and three actions: **Open notebook**,
   **New notebook**, and **Import folder**. Each opens the custom flat file explorer modal directly in
   the matching mode: Open picks an existing notebook folder (`go-pretty-converter.yml`), New picks a
   parent folder + name and scaffolds through engine `init --bare`, and Import turns a folder of
   `.md`/`.mdx`/`.txt` documents into a notebook either in place (`source: .`, no files moved) or by
   copying the documents into a fresh sibling `<folder>-notebook` project. The explorer also offers
   typed path navigation (with `~`), Up/Home shortcuts, folder rows with notebook badges, and
   in-place/copy import toggles. The desktop app reopens the last notebook, view and chapter from local
   session memory on the next launch.
2. **Write** — open a chapter from the collapsible drawer or the centered Notebook page (stats,
   progress, chapter status pills, reorder arrows and template composer) and edit its body in a live
   Notion-style block editor: type `/` for block commands, rely on Markdown shortcuts and inline
   autoformat, hover blocks for `+`/delete controls, rename the title inline, change status pills,
   move/delete safely and run diagnostics via `analyze --json`. Pending edits are journaled to
   `.pretty-converter/drafts/` and recovered automatically if the app closes before autosave. Use the
   command palette (`Ctrl/Cmd+Shift+P` or floating search icon) for navigation and quick actions, and
   the Doctor page to diagnose/adjust environment, settings and notebook issues.
3. **Convert** — pick compact format tiles and options (theme row jumps to document Themes), run
   per-format engine builds with live status, collapsible logs, cancellation and outcome warnings;
   results are recorded in history.
4. **Review history** — inspect compact master-detail revisions, collapsible warnings and artifact
   rows; pin/delete; restore config snapshot.
5. **Customize** — change language in Settings › General, app theme in Settings › Appearance
   (Paper, Ink, reserved **Omarchy** mode that inherits the desktop theme and adapts it live for light
   and dark, or custom themes with duplicate/delete), document themes in Themes, editor size/autosave
   in Settings › Editor, engine paths/status in Settings › Engine, retention in Settings › History
   retention, and about/version in Settings › About.

The UI shell is Notion/Zed-adapted while staying strictly flat (see `DESIGN.md`): a collapsible
236 px workspace drawer (workspace switcher, nav including Doctor, chapter page tree with `+`,
settings, EN/ES) with no persistent appbar; floating drawer/search controls top-left; centered page
surfaces on the `surface` token with `canvas` tonal blocks; soft tints computed from the active
palette; frontmatter-free chapter bodies managed by app chrome. Welcome is a focused Home screen
with recent notebooks and the three explorer actions.

## 3. Functional requirements

### 3.1 Project management
- Open an existing folder containing `go-pretty-converter.yml` (or fall back to defaults and
  create a config on init). Resolve `source` relative to the project root unless absolute.
- Create a project via engine `init --bare` with title/author/theme.
- **Custom file explorer** (`cs-app/app/explorer.rs`): flat modal with Open / New / Import tabs,
  typed path input (Enter navigates, `~` expanded), Up/Home shortcuts, scrollable child-folder list
  with notebook badges, current-folder summary (notebook detection + bounded document count), error
  notices and busy/loading states. It is available from Welcome and from the workspace switcher /
  command palette.
- **Folder adoption** (`cs-domain/adopt.rs`): recursively finds `.md`, `.mdx`, `.txt` documents
  (deterministic order, hidden entries skipped, bounded depth/file/visited limits). Import has two
  modes: **Adopt here** writes `go-pretty-converter.yml` with `source: .` and the folder-derived
  title without moving documents (existing configs open as-is); **Copy to new notebook** copies the
  documents into `<folder>-notebook` next to the source (numeric suffix on conflict) with a fresh
  `source: book` config. Both reject folders without documents.
- Recent projects persisted in settings, newest first.
- Project root is canonicalized; project-scoped operations stay inside the root.

### 3.2 Documents
- Only `.md`, `.mdx`, `.txt` are accepted under the source directory.
- Scanning sorts by frontmatter `[X.Y.Z]` ID with filename-derived fallbacks matching the engine's
  `mdx/` rules (title/id fallback, word counts).
- Create MDX document: next major ID `[N.0.0]`, slugified unique filename, default frontmatter
  (`id`, `title`, `status: Draft`), initial `# Title` body. Optional starter templates (Blank,
  Chapter, Essay, Notes, Blog, Tutorial) are localized via `cs-i18n`.
- Read/write atomically; frontmatter updates preserve body and unknown keys (`Frontmatter::extra`
  and `Config::extra`).
- Rename keeps the document inside the source dir and keeps a supported extension; refuses path
  separators/`..` and existing targets.
- Delete moves the file into `.pretty-converter/trash/<nanos>-<name>`; never hard-deletes.
- Any operation targeting a path outside the configured source dir is rejected.

#### Frontmatter model
Fields: `id` (string `[X.Y.Z]`), `title`, optional `subtitle`, `tags`, `difficulty`, `status`,
`completeness`, `depends_on`, plus arbitrary extra keys preserved on rewrite. A malformed
frontmatter block is a hard parse error matching the engine.

### 3.3 Editor
- **Live block editor (not a code editor)**: the chapter body is edited in place as Notion-style
  blocks — Paragraph, Heading 1–6, Bullet, Numbered, Quote, Code, Callout (`<Warning>`,
  `<DeepDive>`, `<Axiom>`) and Divider — with rich typography, no Split/Preview modes, no raw source
  view and no formatting toolbar. Blocks are auto-growing text areas with inline style runs
  (bold/italic/code/link) rendered through palette-tinted `TextDecoration`s.
- The first Heading 1 equal to the chapter title is hidden in the UI (page title is the single
  title) but preserved in Markdown; renaming the page title updates both frontmatter `title` and the
  matching Markdown heading. Frontmatter is otherwise managed by app chrome (status pills, reorder)
  and preserved verbatim on disk unless changed through UI actions.
- **Automatic shortcuts**: typing `# `…`###### `, `- `/`* `/`+ `, `1. `, `> `, exact ` ``` ` or
  exact `---` at the start of a paragraph converts the block kind and strips the marker (also works
  for pasted/batched prefixes). Completed inline `**bold**`, `*italic*`, `` `code` `` and
  `[label](url)` at the cursor remove markers and apply styles live.
- **Slash menu**: typing `/` at the start of the active block opens a filterable block menu (Text,
  Heading 1–3, Bullet list, Numbered list, Quote, Code, Callout, Divider); Enter selects the first
  match, clicking selects, Esc closes. Hovering any block reveals `+` (insert paragraph below) and
  delete controls in the left gutter; the active block keeps them visible.
- **Keyboard**: Enter splits blocks (headings/quotes/callouts → new paragraph; list items keep their
  kind; empty non-paragraph converts to paragraph; Code inserts a newline); Shift+Enter inserts a
  soft break. Title click enters inline rename; `Ctrl/Cmd+S` saves.
- **Chapter page**: centered 760 px column in a scrolling page — compact header (28 px chapter tile,
  clickable 28 px title, Analyze/Save/Publish), status pills left and words/reading/saved meta right,
  live blocks, tinted diagnostics summary + up to 6 issues (from `analyze --json`) and icon-only
  footer actions (Move up/down, Rename, Delete with two-step confirm chip).
- **Command palette**: `Ctrl/Cmd+Shift+P` (or floating search icon) opens a full-window flat overlay
  with search input and commands: Notebook/New chapter/Convert/History/Themes/Doctor/Settings,
  Appearance/Engine pages, Toggle sidebar, Save, Analyze, Switch notebook, New notebook, Import
  folder, Switch language, and Bold/Italic/Inline code applied to the active text selection. Enter
  runs the first match; Esc/backdrop closes; the panel occludes backdrop clicks. Explorer modal uses
  the same pattern.
- **Settings pages**: General (language), Appearance (app theme cards including the live Omarchy
  slot, duplicate/delete custom, Omarchy inherit status + Reload theme), Editor (Autosave switch,
  text size 13–24 px `A-`/`A+`), Engine (paths, Save/Refresh, status), History retention (10/30/100),
  About. `Settings.sidebar_collapsed` persists the drawer state.
- Autosave with 900 ms debounce (default on) and save-on-switch; explicit Save (button +
  `Ctrl/Cmd+S`, `Cmd+S` on macOS); dirty save state is shown live. Every pending edit also writes a
  local draft after a 320 ms debounce; opening a chapter with a newer draft restores it and shows a
  "Recovered unsaved changes from local memory" notice until the next save removes the draft.
  Navigating away, chapter switches and inline rename end/cancel clear window focus.
- New chapters are created from localized template chips (Blank, Chapter, Essay, Study notes, Blog
  post, Tutorial) in the Notebook composer or via the drawer `+`/command palette (focuses composer).

### 3.4 Conversion
- Formats: PDF, EPUB, Kindle (MOBI default, AZW3 toggle).
- Inputs: output path, document theme (17 builtin engine themes + custom), `fast`,
  `allow_network_fonts` (opt-in with trust warning), tool overrides (engine/chrome/calibre).
- Orchestration: one engine invocation per format (`build --json --format <fmt> --out <path>`),
  deriving per-format output paths like the engine (`resolve_output_path`).
- Progress: stage text, per-format started/finished events, bounded streamed log lines (400),
  outcomes with duration/warnings/errors, open output in OS.
- Cancellation: cancels the running engine and kills the full process tree (Unix process group,
  Windows `taskkill /T /F`).
- Every conversion attempt records a history revision (success/failed/cancelled) unless history
  recording itself fails; failures surface the error.
- Do not add generic engine flags without contract fixtures and typed request fields.

### 3.5 History & artifacts
- Per-project SQLite DB at `.pretty-converter/history.sqlite` (WAL, `synchronous=NORMAL`,
  foreign keys on, `user_version = 1`).
- Tables: `revisions` (version unique, timestamp ms, status, JSON formats/warnings, documents,
  duration, theme, config snapshot, source manifest, engine version, note, pinned) and `artifacts`
  (revision FK cascade, format, original path, SHA-256 hash, blob name, size; unique
  `(revision_id, format)`).
- Artifacts copied content-addressed into `.pretty-converter/artifacts/<sha256>.<ext>`; identical
  outputs deduplicated; orphan blobs cleaned when revisions are deleted/pruned.
- Operations: list newest first, pin/unpin (pinned survives pruning), set note, delete revision
  (+ blob cleanup), restore config snapshot, restore artifact to a destination atomically, retention
  pruning per `history_max_versions` (default 30; UI presets 10/30/100).
- Snapshot stored: config snapshot (config file content) and source manifest (SHA-256 per source
  file). Exact re-export from stored source snapshots is roadmap; currently source manifest only.

### 3.6 Themes
- App themes: builtins Paper/Ink, reserved inherited **Omarchy** (`omarchy`) and custom
  `*.theme.json` in platform config `themes/`. JSON schema version 1. Validate
  name/slugs/colors/radius, forbid shadowing builtin/reserved names (`paper`, `ink`, `omarchy`),
  enforce WCAG AA text contrast checks for builtins. Support list, save, resolve (fallback Paper),
  delete, import (optional overwrite), export.
- **Omarchy inheritance** (`cs-ui/omarchy.rs`): reads flat `colors.toml` from
  `$XDG_STATE_HOME/omarchy/current/theme/colors.toml` or legacy
  `~/.config/omarchy/current/theme/colors.toml` (name from adjacent `theme.name`, fallback
  `~/.config/omarchy/themes/<name>/colors.toml`), without adding TOML dependencies. Adapts dark and
  light palettes into all 17 flat tokens using tonal surface blending and automatic contrast
  enforcement (text/muted AA, semantic/focus ≥ 3:1), choosing readable accent text. Selecting the
  Omarchy card persists `app_theme: "omarchy"`; a background watcher checks the colors file every
  ~2.2 s while selected and re-applies the adapted theme live when the desktop theme changes; the
  Appearance panel also offers Reload theme, shows the detected slug/mode/source path, and falls
  back to Paper colors with a "not detected" state when Omarchy is absent.
- Document themes: engine builtin catalog (17 names/descriptions verified by contract tests) with
  curated preview swatches (hints, not live CSS), plus project/global custom theme discovery and
  engine `theme show/new/add` wrappers.

### 3.7 Settings & i18n
- Persisted `settings.json` (in platform config dir): language, app_theme, autosave,
  editor_font_size, history_max_versions, engine_path, chrome_path, calibre_path,
  sidebar_collapsed, recent_projects. Missing file → defaults; corrupt file → backup `.json.bak` +
  defaults. Legacy keys from older versions are ignored on load. App theme selection/Omarchy mode is
  managed only in Settings › Appearance.
- Save settings atomically.
- Locales: English and Spanish, typed compile-time catalog (`Key` enum, both variants mandatory),
  `t()` and `t_args()`; detect via `LC_ALL` > `LC_MESSAGES` > `LANG` with English fallback; switch
  live and persist.
- All user-visible strings in `cs-app` come from `cs-i18n`; no hardcoded UI text.

### 3.8 Local memory & recovery
- `session.json` in platform config dir stores `last_project`, `last_document` (relative to the
  project root), `last_view`, `last_settings_page`, `show_overview` and `last_explorer_dir`; corrupt
  files are backed up as `session.json.bak` and reset. On launch without a CLI project argument the
  app reopens the remembered notebook (when it still exists) and restores the remembered view,
  chapter, settings sub-page, overview state and explorer folder. Session updates persist
  atomically on project open, chapter selection, view/settings changes and explorer navigation;
  switching projects flushes pending edits before opening the new notebook.
- Draft journal: `.pretty-converter/drafts/<sha256(relative-document)>.draft.json` stores
  `{ document, content, saved_at_ms }` atomically. Edits write a draft after 320 ms; saves remove
  the corresponding draft once the matching edit generation has been written; switching chapters
  restores a differing draft, marks the chapter dirty with a recovery notice and shows unsaved
  state. Planner remains project-contained (paths outside the project root are rejected).

### 3.9 Workspace Doctor
- Dedicated Doctor view (`cs-domain/doctor.rs` + `app/doctor.rs`, sidebar + palette) diagnoses
  engine availability, missing engine/chrome/calibre path overrides, missing recent notebooks,
  missing Omarchy or app theme, missing notebook config/source folder, empty notebooks, malformed
  frontmatter, invalid or duplicate document IDs, and pending drafts; findings are severity-ordered
  (error/warning/info) with localized titles/details.
- Safe adjustments (single finding or Adjust all, deduplicated): create missing config (folder title
  fallback), create source directory, repair document IDs (keep first unique valid ID, renumber
  duplicates/invalid IDs to next free `[N.0.0]`, preserve body, extra keys and frontmatter quoting;
  materialize frontmatter only when an auto-ID document collides), discard drafts, clear missing
  path overrides, clean missing recent projects, reset invalid app theme to Paper, and redetect
  engine. After adjustments the project handle/documents/sidebar and current chapter metadata are
  reloaded from disk, settings are saved, and diagnosis re-runs; opaque engine errors remain
  manual with a notice.

### 3.10 Engine bridge
- Engine discovery order: explicit override → `PRETTY_CONVERTER_BIN` → bundled paths → dev
  `target/engine` → `PATH`. Version probe (`version`).
- Process execution passes `OsString` args directly; never a shell. Cancel is cooperative plus
  process-tree kill.
- CLI surface used: `build --json`, `analyze --json`, `format --json`, `init --json` (and
  `init --bare`), `theme list/show/new/add`, `check --no-color`, `version`. Global args include
  `--no-color --config <project config>` (plus `--verbose` for conversions).
- Parsers for human-readable `check`/`theme list` strip ANSI; JSON responses are typed and
  tolerantly parsed; contract tests validate against the real pinned binary.

### 3.11 Packaging & Windows installer
- The Windows release artifact is `converter-studio-windows-x86_64.msi`, built with WiX Toolset
  v3.14.1 from `installer/windows/converter-studio.wxs` via `scripts/build-windows-msi.sh`.
- Per-user x64 install without elevation to `%LocalAppData%\Programs\Converter Studio` containing
  `converter-studio.exe`, `engine\pretty-converter.exe`, and `LICENSE.txt`; install folder is
  selectable and the wizard offers a launch-on-finish checkbox. A Start Menu shortcut and ARP icon/help
  metadata are registered; uninstall removes files, shortcut and folders, leaving user notebooks and
  settings in place.
- Wizard chrome is flat and Paper-branded: custom banner/dialog BMPs and MIT license RTF with the
  stock `WixUI_InstallDir` flow. ProductVersion comes from the workspace Cargo version and UpgradeCode
  is stable for in-place upgrades.
- The MSI payload is self-contained: static MSVC C runtime (no VC++ redistributable), Rust binary and
  pinned Go sidecar; no Rust/Go toolchain at install or runtime. Headless Chrome auto-download and
  optional Calibre for Kindle remain engine-managed.

## 4. Data formats

### `go-pretty-converter.yml`
Defaults mirror the engine (`title: Document`, `author: go-pretty-converter`, `source: book`,
`output: out.pdf`, etc.). Sections: top-level (`title`, `subtitle`, `author`, `source`, `output`,
`theme`, `css`, `template`, `vars`), `lint` (`require_frontmatter` default `[id, title]`,
`no_duplicate_ids`, `max_heading_depth` default 5), `render` (timeout, paper, margins, header_title,
cover_image), `theme_options`, and preserved unknown keys at each level.

### `settings.json`
JSON object with the fields in §3.7; defaults: autosave true, editor_font_size 17,
history_max_versions 30, sidebar_collapsed false.

### `session.json`
JSON object matching `cs_domain::memory::Session` with `Option` fields and empty defaults.

### Draft files
`.pretty-converter/drafts/<sha256-hex>.draft.json` — `Draft { document, content, saved_at_ms }`.

### Custom app theme JSON
Wrapper: `{ "schema_version": 1, "name": ..., "label": ..., "dark": bool, "radius": u8,
"colors": {17 tokens} }`. Filename `<name>.theme.json`.

### History SQLite
See §3.5. Schema version 1; future changes require migration support (roadmap).

## 5. Non-functional requirements

- **Responsiveness:** `render` never blocks on I/O, SQLite, or engine; background execution via
  `cx.background_spawn`/worker threads. UI lists bounded; logs capped at 400 lines.
- **Visual rules:** flat design constraints, no persistent appbar, collapsible drawer, live block
  editor, Omarchy light/dark adaptation, custom explorer/doctor surfaces and WCAG AA checks per
  `DESIGN.md`.
- **Safety:** path containment enforced in domain; no shell interpolation; atomic writes; trash
  instead of delete; explicit network-font opt-in and trust warning.
- **Security:** process isolation; supply-chain gates (`cargo audit`, `cargo deny`), `unsafe`
  forbidden; secrets never hardcoded. See `SECURITY.md` and `docs/AGENT_RAILS.md`.
- **Reliability:** engine version drift detected by contract tests; corrupt settings recovered;
  pinned revisions survive pruning; cleanup only removes unreferenced artifact blobs.
- **Cross-platform:** Linux, Windows, macOS; Unix process groups vs Windows `taskkill`; platform
  dirs via `directories`; release matrix bundles sidecar beside executable; Windows MSI packages
  the app, sidecar and static CRT for per-user installation.

## 6. Acceptance & verification

- Unit tests across `cs-i18n`, `cs-domain`, `cs-engine`, `cs-ui`; contract tests in
  `cs-engine/tests/contract.rs` against pinned engine `v0.12.1`.
- `make lint`, `make test`, `make deny`, `make audit` pass (`make check`).
- Hook/CI gates in `STACK.md`; manual visual checks recorded in `docs/DESIGN_AUDIT.md`.
