# Design Audit — Converter Studio

Real Linux validation performed on Hyprland/Wayland (1920×1080, scale 1, 1320×880 app window)
using the actual GPUI binary, real engine sidecar (`v0.12.1`), and fresh project folders.

## Evidence (screenshots)

| Screen | Light (Paper / EN) | Dark / Omarchy |
| --- | --- | --- |
| Welcome — Home (recent + Open/New/Import) | `docs/screenshots/welcome-light.png` | — |
| Custom explorer — New notebook | `docs/screenshots/explorer-new-light.png` | — |
| Custom explorer — Import folder (copy) | `docs/screenshots/explorer-import-light.png` | — |
| Notebook overview | `docs/screenshots/overview-light.png` | `docs/screenshots/overview-dark-es.png` |
| Live block editor | `docs/screenshots/documents-light.png` | `docs/screenshots/documents-dark-es.png` |
| Command palette | `docs/screenshots/palette-light.png` | — |
| Workspace Doctor | `docs/screenshots/doctor-light.png` | — |
| Convert | `docs/screenshots/convert-light.png` | — |
| History | `docs/screenshots/history-light.png` | — |
| Themes (document themes) | `docs/screenshots/themes-light.png` | `docs/screenshots/themes-dark-es.png` |
| Settings — General | `docs/screenshots/settings-light.png` | — |
| Settings — Appearance (Paper selected) | `docs/screenshots/settings-appearance-light.png` | `docs/screenshots/settings-dark-es.png` |
| Settings — Editor | `docs/screenshots/settings-editor-light.png` | — |
| Settings — Engine | `docs/screenshots/settings-engine-light.png` | — |
| Omarchy inheritance — Appearance | `docs/screenshots/omarchy-light.png` | `docs/screenshots/omarchy-dark.png` |

Dark screenshots use the real active Omarchy theme **Mecha Green** (`mecha-green`, dark, amber
accent + olive surfaces) and Spanish; the light Omarchy screenshot uses a fixture state root with
**Catppuccin Latte** to validate the adapted light palette end to end.

## Latest validation — Omarchy, explorer/adoption, Doctor, local memory

Validated live on Hyprland/Wayland with an isolated app config (`XDG_CONFIG_HOME`), real Omarchy
state, and a fresh showcase project (`My Book`, 3 chapters with Draft / In progress / Done statuses)
plus temporary folders for adoption/import and crash-recovery tests.

- **App theme in Settings › Appearance**: three 190 px cards in one row (Paper, Ink, Omarchy with
  detected subline `mecha-green · dark`) plus Duplicate/Delete; selecting Omarchy persists
  `app_theme: "omarchy"` and applies the adapted palette immediately. With Omarchy selected, a tonal
  panel below shows "Inherits your current Omarchy UI theme, adapted for light and dark.", detected
  `slug · mode · source path` and a Reload theme action. Custom theme management remains here only;
  the Themes page is exclusively document themes.
- **Omarchy dark & light adaptation**: real Mecha Green produced an olive-black canvas/surface
  hierarchy, amber accent buttons with high-contrast ink text, sage foreground/muted text and
  readable warning/success/danger tokens across Settings, Editor, overview, themes, convert and
  doctor. Fixture light states (Flexoki Light and Catppuccin Latte) produced warm paper-like light
  surfaces, dark ink text, blue accents and distinct tonal steps while preserving AA contrast.
- **Live Omarchy watcher**: while the app stayed on Settings › Appearance with Omarchy selected,
  rewriting the fixture `colors.toml`/`theme.name` from Flexoki Light to Catppuccin Latte updated the
  entire UI and the card label/status/path within ~3 s without restarting; Reload theme also resolves
  the current palette on demand. With a fixture state root lacking Omarchy, the card showed the
  warning subline + Paper fallback, the panel showed "Omarchy theme not detected — using Paper
  fallback", and Doctor reported the omission with an Adjust action.
- **Custom file explorer**:
  - Welcome Home shows recent notebooks plus **Open notebook / New notebook / Import folder**;
    each launches the flat 640 px modal in the matching mode.
  - New mode defaulted the notebook name, navigated via typed path (Enter + Ctrl+A selection),
    previewed the destination `/tmp/opencode/explorer-parent/my-book`, and created **Field Notes**
    through engine `init --bare` (config + `book/` with three sample chapters) before opening it.
  - Import mode on `/tmp/opencode/docs-folder` showed "Not a notebook yet · 2 documents", switched
    between Adopt here / Copy to new notebook hints and actions, adopted in place (created
    `go-pretty-converter.yml` with `title: Docs Folder`, `source: .`, leaving documents untouched),
    and Copy created sibling `/tmp/opencode/docs-folder-notebook` with `book/01-intro.md` +
    `book/02-notes.mdx` and `source: book`.
  - Opening a notebook row with an existing config was validated in Open mode (`Notebook` badge,
    current summary "Notebook detected"); the Open footer warns to use Import when no config exists.
  - Clicking inside the modal initially closed it through the backdrop; fixed by `.occlude()` on the
    panel (also applied to the command palette) and re-verified by clicking the path input, tabs,
    segmented toggles and folder rows.
- **Local memory & recovery**:
  - Session memory persisted `last_project`, relative `last_document`, `last_view`,
    `last_settings_page`, `show_overview` and `last_explorer_dir`. Killing and relaunching reopened
    the remembered notebook directly on the Doctor view with the Omarchy theme applied; the path
    input/navigation also saved the remembered explorer folder.
  - With Autosave toggled off in Settings › Editor, editing the chapter text wrote
    `.pretty-converter/drafts/<sha256>.draft.json` after the debounce while the `.mdx` on disk stayed
    unchanged. Killing the process with `SIGKILL` and relaunching reopened the same chapter with the
    restored sentence, tinted notice "Recovered unsaved changes from local memory", word count
    updated and "Unsaved changes". Clicking Save wrote the composed source to disk, cleared the
    notice/unsaved state, and removed the draft file (0 remaining).
- **Workspace Doctor**:
  - On the kept-clean showcase project it reported "All checks passed" with engine version/path
    metadata. After externally corrupting `book/01-intro.md` to `id: "bad-id"` and adding duplicate
    `[1.0.0]` IDs in `03-extra.md` + `02-notes.mdx`, clicking Check again showed
    `0 errors · 2 warnings · 2 adjustable`, an Invalid chapter ID card and a Duplicate chapter IDs
    card (ordered by severity, localized, with Adjust buttons and Adjust all in the header).
  - Adjust all reported "Applied 2 adjustment(s)", re-ran checks into "All checks passed", and on
    disk produced unique IDs `[3.0.0]` (previously invalid), `[2.0.0]` and `[1.0.0]` while preserving
    titles, bodies, unknown frontmatter keys and quoting style; the sidebar chapter order updated to
    match the new IDs.
  - Doctor with the fixture missing-Omarchy state reported the localized Omarchy warning with an
    Adjust action; domain tests cover resetting the theme, clearing bad path overrides, cleaning
    missing recents, discarding drafts, creating config/source, and materializing auto-ID
    frontmatter on collisions.
- **Convert/History and palette**: Convert ran PDF + EPUB in one click (576 ms / 50 ms in the
  showcase run), surfaced compact outcome rows with warnings and collapsible Engine output; History
  showed revision v1 with PDF/EPUB artifacts and collapsible Warnings (3). The palette listed all 19
  commands (including Doctor, New notebook, Import folder), filtered `doctor`, executed via Enter,
  and accepted clicks inside its panel after occlusion.

## What works visually

- **Minimal, flat, content-first**: no shadows, gradients, decorative borders, 3D or persistent
  appbar. Content pages use `surface` (Paper cream / Ink warm charcoal / adapted Omarchy steps);
  the drawer and tonal blocks use `canvas`; soft pills/callouts/notices use opaque `tint(...)` blends
  from the active palette.
- **Typography**: Linux renders **Noto Sans** with real regular/medium/semibold/bold/italic faces
  (fixing GPUI's Linux `.SystemUIFont` fallback that collapsed weight/italic styling); macOS/Windows
  keep the system font. Page titles 26 px semibold; chapter title 28 px bold; live headings
  30/23/19 px; body 17 px / 1.65; metadata 11.5–12.5 px; code uses the platform mono family.
- **Drawer & shell**: compact 236 px tree with workspace switcher, navigation (Notebook, Convert,
  History, Themes, Doctor), chapter page tree with tiny `+` and status dots, Settings and EN/ES
  switch; collapsed mode leaves only the floating toggle/search icons and a centered page.
- **Explorer & Doctor surfaces**: both use the same flat modal/page grammar — tonal panels, tonal
  segmented controls, no borders, icon tiles, warning/danger notices tinted from the palette.
- **Welcome**: centered minimal start with icon + app name, three clear actions, recent notebooks,
  version and language at the bottom corners.
- **Command palette**: full-window flat backdrop with centered panel, field-style search input,
  icon + label list, selection highlight; `.occlude()` keeps interior clicks working.

## Findings and fixes applied during the audit

| Finding | Resolution |
| --- | --- |
| Clicks inside palette/explorer panels closed the modal because the backdrop intercepted them | Added `.occlude()` to both panels; verified path input, tabs, toggles and rows accept clicks |
| Appearance three cards wrapped into two rows with an orphan Omarchy card and a detached Duplicate button | Cards reduced to 190 px across with a 586 px action row so Paper/Ink/Omarchy sit in one row and actions align |
| Omarchy card subline showed a raw "500 documents" cap on huge folders (home) | Display `500+ documents` when the bounded scan reaches the cap |
| New notebook title looked filled by its placeholder but clicking Create required a value | Prefill the localized default name on opening New mode; destination preview updates live |
| Omarchy labels overflowed the narrower card on long theme slugs | Card label standardized to "Omarchy"; detected slug/mode stays in the tonal subline and inheritance panel |
| Linux `.SystemUIFont` fallback collapsed bold/italic weights | Added `util::ui_font_family()` (Noto Sans on Linux, `.SystemUIFont` elsewhere) across root, inputs and block textareas |
| Duplicate chapter title appeared as page title and leading heading | `BlockEditor` hides a first matching H1 while preserving it in Markdown; rename updates both |
| Empty paragraph placeholders appeared on every empty block | Placeholder appears only on the active empty Paragraph block |
| Slash menu could not be dismissed from keyboard | Root Escape action closes palette; `BlockEditor` Escape action closes slash menu |
| Markdown block shortcuts failed when text arrived pasted/batched | `block_shortcut` detects prefixes at start regardless of cursor position with unit tests |
| Old Split/Preview screenshots/toolbar no longer matched product | Removed obsolete modes, toolbar, settings fields, preview module and old screenshots; refreshed all docs |
| Starter-template bare list placeholders (`1.`, `-`) collapsed in old preview parser | Parser recognizes bare markers; serializer round-trips template lists |
| Earlier audit fixes retained | Selective extra icons via `icon_assets!`, sequential visible chapter numbers, local timestamps, labelled diagnostics, WCAG AA faint contrast, corrupt settings backup, atomic writes/trash |

## Atomic design architecture

```
crates/cs-app/src/
  ui/
    atoms.rs        flat/ghost buttons, toggle chip, segmented option, switch, icon tool button,
                    tonal input shell, icon/text tiles, status dot, eyebrow
    molecules.rs    compact page title, form field, settings row, tinted notice, empty block,
                    status pill, selectable status pill, progress bar
    organisms.rs    collapsible drawer (workspace/nav/chapters/+ /settings/language slots),
                    centered page surface
  app/
    mod.rs          State types + constructor (session, explorer, doctor, Omarchy state)
    actions.rs      Controller actions (project, blocks, drafts, conversion, history, themes,
                    settings, palette, explorer, Doctor, Omarchy watcher)
    shell.rs        Template: collapsible drawer + floating toggle/search + toast + palette + explorer
    welcome.rs      Screen: Home with recent notebooks and Open/New/Import actions
    documents.rs    Route: Notebook overview page vs full-page chapter editor
    notebook.rs     Page: compact book overview, progress, chapter rows, template composer
    editor.rs       Page: title/status/meta header, draft-recovery notice, BlockEditor, diagnostics
    block_editor.rs Entity: live blocks, Textarea auto-grow, decorations, slash menu, hover controls
    palette.rs      Command palette overlay + command list/matching
    explorer.rs     Custom file explorer modal: state, directory listing, New/Open/Import panels
    doctor.rs       Workspace Doctor page: finding copy, Adjust controls, summary/all-good state
    convert.rs      Page: format tiles, theme row, options, compact outcomes, collapsible logs
    history.rs      Page: revision list, tonal detail, artifact rows, collapsible warnings
    themes.rs       Page: document theme gallery cards
    settings.rs     Screen: inner nav + General/Appearance/Editor/Engine/History/About pages
  theme.rs          AppTheme → GPUI Kit theme mapping, tint helper
  util.rs           UI/mono font families, labels, local timestamps, OS open helper
```

Domain counterparts: `cs-domain::{memory,drafts,adopt,doctor}` own session/draft/adoption/doctor
logic with unit tests; `cs-ui::omarchy` owns Omarchy parsing, detection, adaptation and contrast
enforcement.

## Remaining design recommendations

1. **Bundled typography**: bundle one OFL UI font + one mono font for identical Linux/Windows/macOS
   metrics; Linux currently selects Noto Sans, macOS/Windows use system fonts.
2. **Block editing ergonomics**: Arrow Up/Down navigation across blocks, Backspace merge/delete at
   block start, slash-menu arrow-key selection, block drag reorder, and optional true inline caret
   selection formatting menu.
3. **Explorer**: drag-and-drop folder placement, pinned quick places and keyboard list navigation;
   New/Import could offer optional author/theme inputs.
4. **Doctor**: surface Chrome/Calibre auto-detection results beyond override checks and run engine
   `check`/`analyze` as optional deeper checks with inline links to files.
5. **Local memory**: multiple named workspaces, window geometry restore, draft history/diff before
   recovery and an opt-out for auto-resume.
6. **Windows/macOS**: verify native titlebar insets and system font rendering; screenshots in this
   audit are Linux only.
7. **Accessibility**: explicit AccessKit roles/labels/tab order for custom-drawn atoms and a
   screen-reader pass with Orca/VoiceOver/Narrator.
