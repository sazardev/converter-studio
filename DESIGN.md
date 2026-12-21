# Design — Converter Studio

The visual language, interaction model, and UI architecture. Pair with [`DESIGN_AUDIT.md`](DESIGN_AUDIT.md)
for screenshots and real Linux validation notes, and [`SPEC.md`](SPEC.md) for behavior.

## Principles

1. **Notion/Zed-adapted and minimal.** The app follows the Notion page grammar (quiet drawer,
   centered page column, large inline-editable title, property rows, tinted status pills and
   callouts) plus Zed-like restraint (no persistent appbar, collapsible panel, command palette).
   Everything stays strictly flat: **no shadows, no gradients, no decorative borders, no 3D**.
   Soft tints are opaque blends computed from theme tokens.
2. **No appbar; content owns the screen.** There is no persistent top bar or breadcrumb strip. The
   main pane starts directly with the page; only a floating 28 px drawer toggle and search/command
   trigger sit at the top-left. Transient errors appear as a compact toast at the bottom.
3. **Two surfaces.** Content pages sit on the lighter `surface` token; the collapsible drawer and
   tonal blocks (progress/settings/callout/composer backgrounds) use `canvas`. Hierarchy comes from
   tonal steps, spacing, typography, and a single accent.
4. **Write in place, never in code.** Chapters are edited with a live Notion-style block editor:
   headings, paragraphs, list items, quotes, code blocks, tinted callouts and dividers render richly
   while editing. There is no Split/Preview mode, raw source view or formatting toolbar.
5. **Quiet discoverability.** `/` opens the block menu; Markdown shortcuts auto-convert (`# `, `- `,
   `1. `, `> `, ` ``` `, `---`), inline `**bold**` / `*italic*` / `` `code` `` / `[link](url)`
   hide their markers as they apply, block hover reveals `+`/delete controls, and `Ctrl/Cmd+Shift+P`
   (or the floating search icon) opens a command palette.
6. **Focused screens for actions.** Welcome Home exposes recent notebooks plus Open/New/Import
   actions that open the custom file explorer modal directly in the matching mode. Settings has
   dedicated General, Appearance, Editor, Engine, History retention and About pages with their own
   compact navigation.
7. **Local memory and recovery.** Session memory (`session.json`) reopens the last notebook, view,
   chapter, settings page and explorer folder; pending edits are journaled to
   `.pretty-converter/drafts/` and recovered automatically if the app closes before saving.
8. **Adapt to the desktop, stay readable.** Settings › Appearance includes a reserved **Omarchy**
   mode that reads the active `colors.toml`, adapts it for both dark and light with enforced AA
   contrast, follows live theme changes via a background watcher, and degrades gracefully with a
   Reload action and Paper fallback when Omarchy is not detected.
9. **Check and adjust.** The Doctor view diagnoses engine, path overrides, recent notebooks, theme
   availability, notebook config/source, document IDs, parse errors and pending drafts, offering
   safe one-click adjustments with a flat tonal finding list.
10. **Accessible by default.** Explicit focus ring token (`focus`), WCAG AA text contrast enforced
    by tests for builtin themes, labelled controls and visible keyboard focus.
11. **Bilingual layout tolerance.** EN/ES copy must fit without clipped controls or stale
    placeholders; switching language updates live and re-syncs input placeholders.

## App themes & tokens (`cs-ui`)

Two builtin themes: **Paper** (light) and **Ink** (dark, warm charcoal — not pure black). Custom
themes are JSON (`schema_version: 1`, `.theme.json`) in the user config `themes/` dir; names are
slugs, builtin names cannot be shadowed, and deletion/import/export are supported.

Token set (`AppColors`): `canvas`, `surface`, `surface_alt`, `field`, `hover`, `selection`, `text`,
`text_muted`, `text_faint`, `accent`, `accent_hover`, `accent_text`, `success`, `warning`,
`danger`, `info`, `focus`. `AppTheme` adds `name`, `label`, `dark`, `radius` (default 6 logical px).

| Token | Paper | Ink |
| --- | --- | --- |
| canvas | `#F4F1EA` | `#141311` |
| surface | `#FBF9F4` | `#1B1A17` |
| surface_alt | `#ECE8DF` | `#23211D` |
| field | `#F0ECE4` | `#201E1A` |
| selection | `#DDD6C9` | `#35322C` |
| text | `#1C1B18` | `#EEEBE3` |
| text_muted | `#57534B` | `#ABA598` |
| text_faint | `#6E685C` | `#8F897D` |
| accent | `#A8402A` | `#D96C4F` |
| accent_text | `#FFFFFF` | `#17120F` |
| focus | `#1F5FBF` | `#8FB8FF` |

`AppTheme::contrast_issues` checks text tokens against surfaces (AA); tests assert builtins pass.
`theme::tint(base, tone, alpha)` produces opaque flat tinted surfaces for status pills, notices,
callouts and selected blocks without transparency stacking.

## Typography

- **Fonts**: Linux uses **Noto Sans** (`ui_font_family()`) so regular/medium/semibold/bold/italic
  faces render with real weights (GPUI's default Linux fallback previously collapsed weights).
  macOS and Windows keep `.SystemUIFont`. Code blocks use the platform mono family (`mono_family()`).
- **Omarchy adaptation**: raw desktop colors are blended into `canvas` (darkest/deeper step),
  `surface` (background), `surface_alt`/`field`/`hover` tonal steps, `text`/`text_muted`/`text_faint`
  raised to contrast thresholds against all three surfaces, readable `accent` with white/ink
  `accent_text`, semantic tokens (`success`/`warning`/`danger`/`info`) kept ≥ 3:1 on surface and
  `focus` ≥ 3:1 on canvas. Light themes anchor `surface` on `background` and `canvas` on
  `dark_background`, so light Omarchy themes stay warm and paper-like instead of copying terminal
  chrome.
- **Scale**: page titles 26 px semibold; chapter page title 28 px bold; live block headings
  30 / 23 / 19 px bold/semibold; editor body 17 px / 1.65 line height; settings/UI body 13–14 px;
  metadata/eyebrows 11.5–12.5 px. Editor text size is adjustable in Settings › Editor (13–24 px).
- Inline styles: bold = 700 weight, italic = italic face, inline code = accent text on `field`
  background, links = accent + underline.

## Brand mark & installer artwork

- `assets/branding/converter-studio.svg` is the flat brand source: ink rounded tile, paper sheet,
  coral bookmark ribbon and three short text bars built from Paper/Ink tokens. Matching 512 px PNG
  and multi-size ICO (16–256 px) are committed; there are no gradients, shadows, borders or 3D.
- The Windows executable embeds the ICO plus product version strings via `cs-app/build.rs`
  (`winresource`), so Explorer, taskbar and shortcuts show the product identity.
- MSI wizard art lives in `installer/windows/`: `banner.bmp` (493×58) is flat Paper with a Canvas/
  Terracotta right edge, and `dialog.bmp` (493×312) pairs a Canvas artwork panel (brand mark,
  wordmark, `PDF · EPUB · Kindle` tagline) with a clean Paper text column. `license.rtf` mirrors the
  root MIT license for the stock `WixUI_InstallDir` flow (English installer UI).

## Layout & shell

- Atomic design in `crates/cs-app/src/ui/`:
  - `atoms.rs` — flat_button, ghost_button, toggle_button, segment_button, switch,
    icon_tool_button, flat_input, icon_tile, text_tile, status_dot, eyebrow.
  - `molecules.rs` — compact page_title, form_field, setting_row, tinted notice, empty_block,
    status_pill, status_pill_button, progress_bar.
  - `organisms.rs` — collapsible sidebar drawer (workspace switcher, workspace nav, chapter page
    tree, add-page action, settings, EN/ES) and centered scrollable page_surface.
- `app/shell.rs` is the template: collapsible 236 px drawer on `canvas` + main pane on `surface`;
  floating top-left controls (drawer toggle `PanelLeft`/`PanelLeftClose`, command palette search)
  and a bottom error toast when needed. Drawer collapse persists in `Settings.sidebar_collapsed`.
  There is no topbar/breadcrumb.
- **Welcome** (`app/welcome.rs`): Home (icon + app name, Open notebook / New notebook / Import folder
  buttons launching the explorer modal, recent list), with local version and EN/ES at the bottom
  corners.
- **Explorer modal** (`app/explorer.rs`): full-window flat backdrop (`occlude()`d 640 px panel),
  header with folder tile + title + Open/New/Import segmented tabs + close icon; row with Up/Home
  ghost buttons and tonal path input (Enter navigates, `~` expanded); current-folder summary with
  folder icon, notebook detection and bounded `N documents`/`500+` count; scrollable child-folder
  rows with notebook icons/badges; tonal footer panel per mode — Open (primary action or
  "no config" hint), New (notebook name field, destination preview `.../slug`, Create notebook), and
  Import (Adopt here / Copy to new notebook segmented toggle, hint, already-notebook or no-docs
  notice, primary action). Backdrop/Esc close (ignored while busy); creates/copies run in background.
- **Notebook** (`app/notebook.rs`): compact book icon + title, words/reading stats, `n/total` and
  percent above a thin accent progress bar, chapter rows (`01…`, title, status pill, reorder arrows)
  and an inline composer (title input + Add, template chips).
- **Chapter page** (`app/editor.rs`): centered 760 px column inside the scrolling page — compact
  header row (28 px chapter tile, clickable 28 px title, Analyze/Save/Publish), status pills left
  with words/reading/saved meta right, then the live block editor, optional tinted diagnostics,
  and icon-only footer actions (Move up/down, Rename, Delete with two-step confirm chip).
- **Live block editor** (`app/block_editor.rs`): entity managing per-block auto-growing
  `TextareaState`s with palette `TextDecoration` runs. Block kinds: Paragraph, Heading 1–6, Bullet,
  Numbered, Quote, Code, Callout (Tip/Note/Warning with optional title) and Divider. A leading H1
  equal to the chapter title is hidden (page title is the title) while preserved in Markdown. Each
  row has a left gutter with `+` / delete controls revealed on hover or while active. Typing `/`
  opens an inline filterable block menu (Text, Heading 1–3, Bullet, Numbered, Quote, Code, Callout,
  Divider); Enter picks the first match, click selects, Esc closes.
- **Command palette** (`app/palette.rs`): full-window flat backdrop over the app with a centered
  540 px panel on `surface`, search input on `field`, and command rows with icons. Commands cover
  navigation, New chapter, Save, Analyze, Toggle sidebar, Switch notebook, Switch language,
  Appearance/Engine settings pages, and Bold/Italic/Inline code applied to the active selection.
- **Convert** (`app/convert.rs`): compact format tiles, tonal options group with a Theme row
  (navigates to document Themes), output input, Fast/Network fonts/AZW3 chips, one-line trust note,
  primary Convert button, compact outcome rows and collapsible engine output.
- **History** (`app/history.rs`): compact revision list (version + status dot + formats/time) and a
  tonal detail panel with status pill, meta line, ghost actions, artifact rows and collapsible
  warnings.
- **Themes** (`app/themes.rs`): minimal document-theme gallery cards (preview + name + selected
  dot); app appearance lives in Settings › Appearance.
- **Settings** (`app/settings.rs`): full-height layout with its own 200 px navigation and dedicated
  pages — General (language), Appearance (App theme eyebrow, three-across 190 px cards Paper / Ink /
  Omarchy with detected status subline and custom cards, Duplicate/Delete for custom themes,
  and an Omarchy tonal panel with inherit description, detected slug · mode · source path and Reload
  theme when selected), Editor (Autosave switch, text size `A- 17 A+`), Engine (paths,
  Save/Refresh, status dot + version), History retention (10/30/100) and About (version, engine).
- **Doctor** (`app/doctor.rs`): centered page with title + Check again and Adjust all buttons,
  hint line, engine version/path meta line, tonal summary line (`N errors · N warnings · N
  adjustable`), flat tonal finding cards (severity icon, title, detail, Adjust button) and a success
  notice after adjustments; when no findings remain it shows a centered CircleCheck tonal block with
  "All checks passed".
- Business actions stay in `app/actions.rs`; state lives in `app/mod.rs`.

## Interaction patterns

- **Block editing**: click any block to focus; Enter splits a block (headings/quotes/callouts →
  new paragraph, list items keep their kind; empty non-paragraph converts to paragraph; code blocks
  insert a newline), Shift+Enter inserts a soft line break. Auto-growing blocks wrap internally.
- **Markdown shortcuts**: at the start of a paragraph `# `…`###### `, `- `/`* `/`+ `, `1. `,
  `> `, exact ` ``` ` and exact `---` convert block kinds and strip markers (also works when pasted
  or batched). Completed inline `**bold**`, `*italic*`, `` `code` `` and `[label](url)` at the
  cursor remove markers and apply styles live.
- **Hover controls**: every block row reveals `+` (insert paragraph below) and trash (delete) in its
  left gutter on hover; the active block keeps them visible.
- **Command palette**: `Ctrl/Cmd+Shift+P` or the floating search icon opens it; typing filters;
  Enter runs the first match; Esc or clicking the backdrop closes.
- **Save model**: autosave is on by default (900 ms debounce) and switching documents saves pending
  edits; explicit Save (`Ctrl/Cmd+S` + page action), dirty save state and Analyze diagnostics remain.
  Navigating away, chapter switches and inline title rename end/cancel clear window focus.
- **Title rename**: click the large chapter title (or footer pencil) for inline editing; saving
  updates frontmatter `title` and the matching Markdown heading, keeping the body clean.
- **Destructive actions are two-step.** Document delete asks confirm via a tinted chip, then moves
  the file to `.pretty-converter/trash/` (never hard-deletes). Revision delete and config restore
  are explicit actions with clear labels.
- **Long work is observable and cancellable.** Conversion shows stage text, compact per-format
  outcomes, collapsible bounded streamed logs, and a cancel control that kills the engine process
  tree.
- **Trust surface.** "Allow network fonts" is opt-in; a short trust note sits in Convert; only
  trusted MDX projects should be converted (see `SECURITY.md`).
- **Language switch** is instant, persisted, and re-syncs placeholder text and block placeholders.
- **Local memory**: opening a notebook or chapter, changing views/settings pages, collapsing the
  drawer or navigating the explorer updates persisted memory; the next launch with no CLI argument
  reopens the last notebook and exact view/chapter (if the folder still exists). Unsaved edits are
  journaled as drafts; reopening a chapter with a differing draft restores it with a tinted
  "Recovered unsaved changes from local memory" notice, marks the chapter dirty, and clears the
  draft once saved. Switching notebooks flushes any pending document first.
- **Omarchy theme mode**: selecting the Omarchy card applies the adapted current palette; the
  watcher updates the UI and card swatch live when `colors.toml`/`theme.name` changes; Reload theme
  refreshes the preview/detected status; when missing the card shows a warning dot + Paper fallback
  and selecting it still works with the store reporting not detected.
- **Explorer flow**: opens from Welcome actions or workspace switcher/palette; starts at the
  remembered explorer folder (fallback project parent/home); every navigation runs list+doc scan in
  background and reverts the path text on error; folder rows with a notebook badge open existing
  projects; Adopt creates only `go-pretty-converter.yml`; Copy writes documents into a new sibling
  notebook preserving subfolders, skipping hidden/other files and cleaning up on failure.
- **Doctor flow**: entering the page starts checks in background; each Adjust or Adjust all applies
  unique fixes in background, saves settings, reloads the project handle/documents/current chapter
  frontmatter, resets the app theme at once if the theme was invalid, refreshes engine detection
  (which re-runs checks) and re-diagnoses with a "Applied N adjustment(s)" note.

## Component rules for contributors

- Add user-visible text only through `cs_i18n::Key` with both `en` and `es`; never hardcode strings
  in `cs-app`. Overlay panels must `.occlude()` their surface so backdrop clicks do not steal clicks
  inside the panel. Add `Sparkles`, `Stethoscope`, `FolderPlus`, `Import` to `StudioExtraIcons` when
  new pages need them (already registered).
- New visual need → first try tonal surface steps, spacing, typography, `tint(...)` soft surfaces,
  or the accent; do not introduce borders/shadows/gradients/3D. Keep the focus ring visible on
  every interactive atom.
- Put layout blocks in the right atomic layer: single control → atom, small composite → molecule,
  shell/workspace block → organism, page-specific composition → `app/<page>.rs`. Pure block
  parsing/serialization/autoformat logic belongs in `cs-domain::blocks` with unit tests.
- Never put filesystem/SQLite/engine work in `render`; use background tasks (`cx.background_spawn`
  or worker threads) and bound collections rendered in UI.
- Icons beyond GPUI Kit's default bundle are added selectively to `StudioExtraIcons` via
  `icon_assets!` rather than pulling in the full Lucide catalog.
- Preserve equal-width control rows and split-line hints tied to their option.
- Document page/palette changes with updated screenshots in `docs/screenshots/` when realistic.

## Accessibility checklist

- Visible `focus` token on all interactive elements; keyboard reachable controls.
- Labels/roles/states for custom-drawn atoms (AccessKit roles are still a roadmap item).
- Contrast checks for text tokens on `canvas`/`surface` for builtin themes; validate custom themes
  with `contrast_issues`.
- Empty/loading/error states use localized notices; avoid color-only status (use label + color).

## Known design debt

- Bundling one OFL UI font + one mono font for identical cross-platform metrics remains pending
  (Linux currently selects Noto Sans; macOS/Windows use system fonts). Omarchy inheritance is
  Linux/Omarchy-specific by nature and shows a Paper fallback elsewhere.
- Accessibility roles/labels/tab order on custom atoms and screen-reader pass (Orca/VoiceOver/
  Narrator) pending.
- Cross-block keyboard niceties (Backspace merge at block start, arrow up/down between blocks,
  slash-menu arrow selection), sidebar drag reorder, block drag handles, heading outline, and
  custom slash commands remain roadmap items; many engine options, preview (`serve`), command palette
  extensions and inline diagnostics polish are tracked in `docs/ROADMAP.md`. Local memory currently
  tracks one active notebook; multiple named workspaces, window geometry restore and richer draft
  history remain roadmap items.
