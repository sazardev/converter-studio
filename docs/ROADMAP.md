# Converter Studio — Full Product Roadmap

Nothing here is a throwaway MVP. Milestones describe build order; all items are part of the product
definition. Checked items exist in the repository today and have automated coverage.

## 1. Foundations & quality gates

- [x] Workspace with `cs-i18n`, `cs-domain`, `cs-engine`, `cs-ui`, `cs-app`
- [x] Pinned toolchain (`rust-toolchain.toml`, Rust 1.100.1) and pinned GPUI Kit 1.0.0
- [x] Strict flat design tokens + Paper (light) / Ink (dark) app themes
- [x] Typed EN/ES i18n catalog with compile-time parity and non-empty tests
- [x] Atomic design system (`ui/atoms`, `ui/molecules`, `ui/organisms`) with template + page modules
- [x] Real Linux/Wayland validation with screenshots and design audit (`docs/DESIGN_AUDIT.md`)
- [x] `rustfmt.toml`, `clippy.toml`, workspace lints (`unsafe_code = "forbid"`, unwrap/expect, perf)
- [x] Pre-commit hook: fmt + typos + clippy `-D warnings`
- [x] Pre-push hook: hook gate + pinned engine build + tests + cargo-deny + cargo-audit
- [x] CI: lint, typos, supply chain, 3-OS test matrix with pinned engine contract tests
- [x] Cargo profiles tuned for runtime speed and compile-time RAM (thin LTO, line tables, dep opt-level)
- [x] Release workflow scaffold for Linux/macOS/Windows with bundled sidecar
- [x] Flat brand icon assets (SVG/PNG/multi-size ICO) + Windows executable icon/version resources
- [ ] .desktop entry and macOS Info.plist
- [x] Windows MSI installer: per-user, branded WixUI, bundled sidecar, static CRT, Start Menu shortcut
- [ ] Installers: AppImage/tar.gz + .deb (Linux), NSIS/optional desktop shortcut (Windows), universal `.app` + dmg (macOS)
- [ ] Code signing + notarization (Apple Developer ID, Windows certificate via secrets)
- [ ] Auto-update check with signed release metadata
- [ ] `cargo-machete` unused-dependency check, `cargo-semver-checks` where relevant, coverage reporting
- [ ] Benchmark harness (startup time, frame budget, memory RSS, conversion latency telemetry)
- [ ] UI integration tests with `gpui-kit` test-support (headless window flows: open project, save,
      conversion, conflict, language switch)

## 2. Engine bridge (core untouched)

- [x] Sidecar discovery (override → env → bundled → dev target → PATH), version probe
- [x] No-shell process execution, streamed stdout/stderr, Unix process-group / Windows tree cancel
- [x] Typed `build --json`, `analyze --json`, `format --json`, `init --json` contracts
- [x] Tolerant `check --no-color` parser + `theme list` parser + ANSI stripping
- [x] Per-format orchestration with per-format lifecycle, timing, warnings, cancel
- [x] Contract tests vs. pinned engine `v0.12.1` (version, themes, check/analyze, format, EPUB, errors,
      custom theme scaffold)
- [ ] Chrome/Calibre requirement diagnostics surfaced in Settings (detect, test, guide)
- [ ] Preview via engine `serve` on a free port + open in browser; stop server on project switch/close
- [ ] Import `.txt` wizard calling `format` with preview before write, no silent overwrite
- [ ] Optional richer progress if the core later adds NDJSON events (adapter seam already isolated)

## 3. Projects & files

- [x] Open existing folder, scaffold new project via engine `init --bare`, recent projects list
- [x] Custom flat file explorer modal (Open / New / Import tabs, typed path bar with `~` + Enter,
      Up/Home, folder list with notebook badges, bounded current-folder doc counts, error/loading states)
- [x] Folder adoption/import: in-place `source: .` config or copy docs into a fresh sibling notebook
- [x] Local session memory: auto-reopen last notebook + view/chapter/settings page/explorer folder
- [x] Draft journal under `.pretty-converter/drafts/` with auto-recovery notice + save clearing
- [x] Workspace Doctor: environment/settings/notebook checks and safe one-click adjustments
- [x] Document scan sorted by `[X.Y.Z]` with filename-derived fallback IDs/titles
- [x] Create MDX document with unique ID/file name; atomic write; save
- [x] Delete moves to `.pretty-converter/trash` instead of hard delete (with two-step confirm)
- [x] Path containment checks inside source directory; safe renames in domain layer
- [x] Settings persistence with atomic writes and corrupt-file backup
- [x] UI: rename chapter (frontmatter title + matching heading)
- [ ] Duplicate chapter, drag-and-drop import
- [ ] Frontmatter visual form synced to raw MDX block (preserve formatting/extra keys)
- [x] Reorder chapters up/down by swapping `[X.Y.Z]` IDs (keeps filenames and content)
- [ ] Assisted bulk ID renumbering preview
- [ ] External change watcher (`notify`) with reload/overwrite/conflict diff bar
- [x] Debounced autosave (900 ms) + save-on-switch protection
- [ ] Crash recovery journal for unsaved buffers
- [ ] Search/filter across documents and full-content search
- [ ] Project config editor (all fields) with unknown-key preservation and raw YAML view

## 4. Editor (first-class)

- [x] Live Notion-style block editor: headings, paragraphs, lists, quotes, code, tinted callouts and
      dividers edited in place — replaces Split/Preview and raw-source code-editor modes
- [x] Inline style runs (bold, italic, code, links) rendered on palette tints; automatic
      `**bold**` / `*italic*` / `` `code` `` / `[link](url)` and block Markdown shortcuts
- [x] Slash block menu (`/`) with filtering, click/Enter select and Esc close; hover `+`/delete
      block gutter controls; active-block visibility
- [x] Command palette (`Ctrl/Cmd+Shift+P`): navigation, new chapter, save/analyze, sidebar toggle,
      settings pages, language/notebook switch and selection formatting
- [x] Chapter page: click-to-rename title (updates frontmatter + matching hidden H1), status pills,
      words/reading/saved meta, Analyze/Save/Publish, diagnostics summary, icon footer actions
- [x] Clean body-only editing surface with managed frontmatter chrome; autosave (900 ms) +
      save-on-switch + explicit Save (Ctrl/Cmd+S)
- [x] Localized chapter templates (Blank, Chapter, Essay, Study notes, Blog post, Tutorial) in
      compact notebook composer
- [x] Compact notebook overview (progress line, status pills, reorder arrows), Welcome Home/Open/New
      screens, collapsible persisted drawer, no appbar, floating controls, command palette overlay
- [x] Focused Settings sub-pages (General, Appearance, Editor, Engine, History retention, About)
      with app theme cards, text size and autosave controls
- [x] Panel-free Linux typography with Noto Sans weights/italics; tinted palette pills/callouts
- [ ] Cross-block keyboard ergonomics: Arrow Up/Down between blocks, Backspace merge/delete at block
      start, slash-menu arrow selection, Tab/Shift-Tab list indentation
- [ ] Block drag reorder + drag/add handles; heading outline/TOC panel
- [ ] Inline diagnostics (gutter markers, underlines, problems panel navigation) from local checks +
      debounced `analyze --json` / `check`
- [ ] Open in external editor; reveal in file manager
- [ ] Large-file safeguards: virtualized block list, bounded diagnostics rendering
- [ ] Slash menu custom commands / templates and keyboard shortcut customization

## 5. Conversion (full engine surface)

- [x] PDF / EPUB / Kindle (MOBI or AZW3) format selection
- [x] Output path input, document theme picker (builtin + project/global custom), fast toggle,
      network-fonts opt-in with trust warning, AZW3 toggle
- [x] Live stage text, streamed logs (bounded), outcomes with warnings/errors, open output in OS
- [x] Cancellation kills engine + Chrome/Calibre tree
- [ ] Expose **every** remaining engine option in UI: title/subtitle/author overrides, CSS/template,
      cover image, timeout, language, colors (primary/accent/text/muted/bg), fonts
      (heading/body/code/Google Fonts), sections (cover/TOC/page numbers/header), density,
      paper size, margins, header title, vars, lint options (require frontmatter, duplicate ids,
      max heading depth), outline/tagged-PDF toggles, chrome/calibre paths
- [ ] Effective-settings summary with source (config vs CLI override) and "save to config" action
- [ ] Presets (Fast, Print, Ebook) + custom presets stored per project
- [ ] Conversion queue (multiple jobs, sequential/parallel limit, per-job retry, history)
- [ ] Preflight panel (source exists, output writable, Chrome/Calibre availability, docs count)
- [ ] Rich PDF audit presentation + jump-to-issue for content diagnostics
- [ ] HTML preview via engine `serve` (live reload in browser)

## 6. History & export versioning

- [x] SQLite WAL history DB per project in `.pretty-converter/`
- [x] Numbered revisions with status, formats, docs, duration, theme, engine version, warnings
- [x] Content-addressed artifacts (`artifacts/<sha256>.<ext>`) with dedup and atomic copy
- [x] Config snapshot + source manifest (sha256 per file)
- [x] Pin/unpin, delete revision (cleans unreferenced blobs), restore config snapshot,
      retention pruning (10/30/100)
- [x] History view with revision list, detail, artifacts, warnings, open output
- [ ] Source snapshot content-addressed store for exact historical re-export
- [ ] Re-export exact revision, diff config/manifest between revisions, revision notes/tags UI
- [ ] Artifact "reveal in folder" and restore artifact to chosen path
- [ ] Export history/artifact bundle as zip; size accounting per project
- [ ] DB migrations framework + schema version tests

## 7. Themes

- [x] Flat app themes: tokens, Paper/Ink builtins, WCAG contrast checks, JSON schema version 1
- [x] Custom app theme store (save/list/resolve/delete/import/export, reserved-name protection)
- [x] App theme management in Settings › Appearance with live swatches, apply, duplicate, delete custom
- [x] Omarchy UI inheritance: active `colors.toml` parsing, light/dark contrast-adaptive palette,
      live watcher, Reload theme, detected status and Paper fallback when unavailable
- [x] Engine theme catalog with 17 builtin previews, engine descriptions verified by contract tests
- [x] Engine custom theme discovery + selection; `theme new/add/show` in engine crate
- [ ] Visual app-theme editor (all color tokens, radius, live preview, contrast diagnostics)
- [ ] Import/export app themes from UI
- [ ] Engine theme management UI: scaffold from builtin, import `.theme.yml`/`.css`, edit all
      `theme_options`, preview resolved CSS (`theme show`), project vs global scope
- [ ] Optional palette sync: derive/import app theme tokens from engine theme palettes
- [ ] Custom fonts strategy (bundled OFL fonts for consistent cross-platform typography)

## 8. Settings, i18n, accessibility, polish

- [x] Settings sub-pages (General, Appearance, Editor, Engine, History retention, About) with inner nav
- [x] Welcome Home with Open/New/Import explorer actions + recent notebooks
- [x] Overlay panels (command palette, explorer) occlude backdrop clicks; Esc/backdrop close
- [x] Language switch (EN/ES) persisted and instant; editor/retention/engine/chrome/calibre paths
- [x] Engine path override + redetect; tool paths save
- [x] Keyboard action binding for Save; flat buttons/icons with visible focus colors
- [x] Live-apply editor prefs (autosave, text size) + live block palette/theme updates
- [x] Command palette overlay (Ctrl/Cmd+Shift+P) with navigation/actions/settings/formatting
- [ ] Full block/slash keyboard navigation, configurable shortcuts, native menus
- [ ] Complete AccessKit roles/labels/states across every interactive element
- [ ] Empty/loading/error states for every flow; non-blocking toasts/notifications
- [ ] Additional locales (catalog structure already supports adding without code changes)
- [ ] App chrome: custom titlebar option, window geometry persistence, single-instance handling, multiple named workspaces
- [ ] Performance profiling pass: frame budget ≤8–16 ms, virtualized lists, no render allocations
      from large string clones where avoidable

## 9. Distribution & operations

- [x] Sidecar build script with sibling checkout / module-proxy fallback and pinned version
- [x] CI + release workflows scaffolded with bundled sidecar layout (`engine/pretty-converter`)
- [ ] Universal macOS binary packaging (engine lipo + app), Info.plist, notarization
- [x] Windows MSI installer (per-user, branded WixUI, bundled sidecar, static CRT) + resource/icon
- [ ] Windows Authenticode signing (MSI/EXE) and installer locale selection (EN/ES)
- [ ] Linux AppImage + .desktop + icon theme + Vulkan/Wayland/X11 notes
- [ ] Release notes automation, checksums, SBOM
- [ ] Crash/error reporting opt-in with local logs, privacy-first defaults
- [ ] Documentation site/user guide (EN/ES)
