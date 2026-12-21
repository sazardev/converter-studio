# Changelog

All notable changes to Converter Studio are documented here. Format follows Keep a Changelog and
SemVer.

## [Unreleased]

## [0.4.1] - 2026-12-20

### Fixed

- **Windows MSI validation**: per-user components now use HKCU registry key paths (ICE38) and install directly under `%LocalAppData%\Converter Studio` with cleanup entries (ICE64), so the Windows release job links and publishes the MSI.

## [0.4.0] - 2026-12-20

### Added

- **Windows MSI installer**: flat Paper-branded per-user x64 installer built with WiX Toolset v3.14.1
  (`scripts/build-windows-msi.sh`, `installer/windows/`) that bundles `converter-studio.exe`, the
  pinned engine under `engine\`, `LICENSE.txt`, a Start Menu shortcut, install-folder selection and a
  launch-on-finish checkbox; includes ARP metadata/icon and a stable UpgradeCode for upgrades.
- **Brand icon & Windows resources**: flat Paper/Ink brand mark (`assets/branding/` SVG, 512 PNG,
  multi-size ICO) and Windows-only `winresource` build script embedding the icon and version strings
  into `converter-studio.exe`.
- **Self-contained Windows runtime**: `.cargo/config.toml` links the MSVC C runtime statically for
  `x86_64-pc-windows-msvc`, so the MSI/zip run without the VC++ redistributable; the release workflow
  downloads the checksum-verified WiX Toolset, builds `converter-studio-windows-x86_64.msi`, and
  publishes it alongside the Linux/macOS/Windows archives.

## [0.3.0] - 2026-12-20

### Added

- **Notion/Zed-style workspace shell**: collapsible workspace drawer (persisted `sidebar_collapsed`), no
  persistent appbar, floating drawer/search controls, frameless centered page surfaces, and a minimal
  error toast. The drawer holds the workspace switcher, navigation, chapter page tree with `+`, settings
  and EN/ES switch.
- **Notion overview & chapter workflow**: compact notebook page with book stats, thin progress line,
  chapter rows (status pills, word-free minimal layout, reorder arrows) and inline template composer
  (Blank, Chapter, Essay, Study notes, Blog post, Tutorial — EN/ES).
- **Live block editor (WYSIWYG blocks)**: headings, paragraphs, list items, quotes, fenced code,
  tinted callouts (`<DeepDive>`, `<Axiom>`, `<Warning>`) and dividers are edited in place with rich
  typography — no Split/Preview modes, no raw source view and no formatting toolbar. The first heading
  matching the chapter title is hidden so the page title is the single title; renaming updates both
  frontmatter and Markdown heading.
- **Automatic Markdown shortcuts**: `# `…`###### `, `- `/`* `/`+ `, `1. `, `> `, ` ``` `, `---`
  convert block types as you type; completed inline `**bold**`, `*italic*`, `` `code` `` and
  `[label](url)` render their styles and hide the markers. Inline code/links use palette tints.
- **Slash command menu (`/`)**: type `/` in a block to open a filterable block menu (Text, Heading 1–3,
  Bullet list, Numbered list, Quote, Code, Callout, Divider), select with Enter or click, close with
  Esc. Hovering any block reveals `+` (insert paragraph below) and delete controls; the active block
  keeps them visible.
- **Command palette**: Zed/Notion-style overlay (`Ctrl/Cmd+Shift+P` or the floating search icon) with
  navigation, new chapter, save/analyze, sidebar toggle, language switch, notebook switch, settings
  pages and selection formatting (Bold/Italic/Inline code). Enter runs the first match; Esc or backdrop
  closes.
- **Focused screens for actions**: Welcome Home shows recent notebooks plus Open notebook / New
  notebook / Import folder actions that open the custom file explorer modal in the matching mode.
  Settings has dedicated sub-pages with its own compact navigation: General, Appearance (Paper/Ink/
  Omarchy/custom cards, duplicate/delete), Editor (autosave, text size), Engine (paths, detection,
  status), History retention and About.
- **Custom file explorer & folder adoption**: flat 640 px modal with Open / New / Import tabs, typed
  path bar (Enter navigates, `~` expanded), Up/Home shortcuts, scrollable child-folder rows with
  notebook badges, current-folder summary (notebook detection + bounded document count with `500+`),
  and per-mode footer panels. Import turns a folder of `.md`/`.mdx`/`.txt` documents into a notebook
  either in place (`source: .` config, no files moved) or by copying documents into a fresh sibling
  `<folder>-notebook` project. New creates via engine `init --bare` in the chosen parent; Open picks
  a folder containing `go-pretty-converter.yml`. Added `cs_domain::adopt` with bounded deterministic
  document scanning and cleanup on failed imports.
- **Local memory, drafts and persistence**: new `session.json` (`cs_domain::memory::Session`) remembers
  last notebook, chapter, view, settings sub-page, overview state and explorer folder; launches
  without CLI arguments auto-reopen the remembered notebook and exact view/chapter. Newly added
  `cs_domain::drafts::DraftStore` journals unsaved composed sources under
  `.pretty-converter/drafts/<sha256>.draft.json` after a 320 ms debounce, restores differing drafts
  when opening a chapter with a tinted "Recovered unsaved changes from local memory" notice and
  unsaved state, and removes the draft when the matching save completes. Switching notebooks flushes
  pending edits before replacing the project.
- **Omarchy UI theme inheritance**: reserved `omarchy` app theme mode in Settings › Appearance
  (`cs-ui::omarchy`) parses the active Omarchy `colors.toml` (state or legacy config location,
  no new TOML dependency), adapts both dark and light palettes into all 17 flat tokens with tonal
  surface blending and automatic WCAG contrast enforcement, and shows a live status subline
  (`Omarchy` card with detected status subline, detected slug · mode · source path panel, Reload
  theme). A background
  watcher checks the active colors file while the mode is selected and re-applies the theme live when
  the desktop theme changes; missing Omarchy falls back to Paper with a "not detected" state.
- **Workspace Doctor**: dedicated sidebar/palette page and `cs_domain::doctor` diagnose engine
  availability, missing engine/Chrome/Calibre overrides, missing recent notebooks, missing Omarchy
  or app theme, missing notebook config/source directory, empty notebooks, malformed frontmatter,
  invalid/duplicate document IDs and pending drafts. Safe adjustments (single or Adjust all) create
  config/source dir, repair IDs (preserving bodies/extra keys/quoting and materializing frontmatter
  only for colliding auto IDs), discard drafts, clear bad overrides, clean recent projects, reset the
  app theme to Paper and redetect the engine; settings save, project/documents/chapter metadata reload
  and checks re-run with an applied-adjustments note.
- **New extra icons** via selective `StudioExtraIcons`: Stethoscope, FolderPlus, Import, Sparkles.
- **Minimal pages**: Convert uses compact format tiles, a theme row that jumps to document Themes, short
  options and collapsible engine output; History is a compact master-detail panel with collapsible
  warnings; Themes is a clean document-theme gallery (app appearance moved to Settings › Appearance).

### Changed

- Editor edits the clean chapter body; frontmatter metadata is managed by app chrome and preserved
  verbatim unless changed through UI actions. Autosave (900 ms) and save-on-switch stay enabled by
  default; focus is cleared when navigating away or finishing inline title rename.
- Removed Split/Preview layouts, the persistent formatting toolbar, line-numbers/folding/word-wrap/
  editor-mode settings UI and their persisted fields (old settings files still load; unknown keys are
  ignored). Linux UI uses Noto Sans so bold/semibold/italic faces render properly; macOS/Windows keep
  the system UI font. Editor syntax token projection is replaced by live block typography and inline
  styles.
- Palette, typography and copy tightened throughout: no appbar, no marketing subtitles, shorter action
  labels, compact settings groups, tonal config controls, and refreshed screenshots
  (`docs/screenshots/`, including explorer/doctor/Omarchy surfaces). Overlay panels (palette and
  explorer) now occlude backdrop clicks so interactions inside the panel are never intercepted.
- Removed the Welcome Open/New focused screens in favor of the custom explorer modal (Open/New/Import
  tabs); removed the obsolete `welcome-new-light.png` screenshot.
- Markdown preview/block parsing handles bare list placeholders (`1.`, `-`) from starter templates and
  preserves styles/links through editable blocks.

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
