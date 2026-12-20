# Design Audit — Converter Studio

Real Linux validation performed on Hyprland/Wayland (1920×1080, scale 1, 1320×880 app window)
using the actual GPUI binary, real engine sidecar (`v0.12.1`), and a copy of the bundled demo book.

## Evidence (screenshots)

| Screen | Light (Paper / EN) | Dark (Ink / ES) |
| --- | --- | --- |
| Welcome | `docs/screenshots/welcome-light.png` | — |
| Documents | `docs/screenshots/documents-light.png` | `docs/screenshots/documents-dark-es.png` |
| Convert | `docs/screenshots/convert-light.png` | — |
| History | `docs/screenshots/history-light.png` | — |
| Themes | `docs/screenshots/themes-light.png` | `docs/screenshots/themes-dark-es.png` |
| Settings | `docs/screenshots/settings-light.png` | `docs/screenshots/settings-dark-es.png` |

## Real interaction tests

- Opened the demo project from the welcome screen (typed path + button click).
- Documents view: list ordered by `[X.Y.Z]`, syntax highlighting, word counts, saved state.
- Analyze: ran `analyze --json`; panel showed `0 errors · 0 warnings · 0 improvements`.
- Convert: PDF + EPUB → `out.pdf` (952 ms, 97.7 KB) and `out.epub` (50 ms, 7.0 KB), with audit
  warnings surfaced (`duplicate-id`, several `low-contrast` findings).
- History: revision `v1` persisted in `.pretty-converter/history.sqlite`; PDF/EPUB artifacts stored
  content-addressed under `.pretty-converter/artifacts/`; local timestamp shown.
- CRUD: created `ui-smoke-doc.mdx` (`[2.0.0]` auto-assigned), edited and saved it, then deleted it
  with two-step confirmation; verified the file moved to `.pretty-converter/trash/` (not hard-deleted).
- Themes: switched Paper → Ink and back; WCAG contrast checks pass for all text tokens.
- i18n: switched EN → ES; every page updated instantly; input placeholders re-synced.
- Window persistence: app decoded settings and restored Ink/ES state across launches (then reset to
  Paper/EN for the default screenshots).

## What works visually

- Strict flat language holds: no shadows, no gradients, no decorative borders, no 3D. Hierarchy comes
  from warm tonal surface steps (`canvas` → `surface` → `surface_alt` → `selection`), spacing, and a
  single terracotta accent.
- Clear 3-level type hierarchy (24–34 px page/hero titles, 13–15 px content, 11–12 px metadata) with
  consistent 6 px control radius.
- Sidebar is calm and scannable: brand + tagline, project context, five nav destinations, recents,
  engine status, and a clear EN/ES segmented switch.
- Editor view keeps chrome minimal so MDX content stays the hero; syntax colors work on both themes.
- Themes screen communicates the theme system visually through in-card swatches, not fake images.
- Settings rows use full-row tonal blocks with trailing toggles; easy to scan and click.
- Dark Ink palette is warm charcoal, not pure black; accent retains contrast on dark surfaces.

## Findings and fixes applied during the audit

| Finding | Resolution |
| --- | --- |
| Single 3,695-line `app.rs` mixed state, actions, and rendering | Split into `app/{mod,actions,shell,welcome,documents,convert,history,themes,settings}.rs` plus `ui/{atoms,molecules,organisms}.rs` and `util.rs` |
| Language switch left input placeholders in the previous language | `set_language` now updates every `InputState` placeholder with the current window context |
| Welcome "Project title" placeholder collided with Documents "New document" placeholder | Added dedicated `project_title_input`; each input has its own localized placeholder |
| History timestamps displayed UTC instead of local time | `format_timestamp` converts to the current local offset |
| Documents header duplicated the ID (`[1.0.0] [1.0.0]-intro.mdx`) | Header now shows the project-relative path (`book/[1.0.0]-intro.mdx`) plus saved state |
| Diagnostics counts were unlabeled (`0 / 0 / 0`) | Localized labeled summary: `N errors · N warnings · N improvements` |
| Format cards had unequal widths; two hints were concatenated | Cards share `flex_1`; hints are split lines tied to their option; trust warning is a tonal notice |
| Welcome language control only showed the other language | Explicit EN/ES segmented pair with active state on both Welcome and Settings |
| `text_faint` tokens fell below 4.5:1 on small labels | Adjusted Paper `#6E685C` and Ink `#8F897D`; added 3 contrast assertions per theme |
| Engine path field used the long hint as placeholder (oversized/inconsistent) | Short placeholder (`Auto-detect` / `Detección automática`) + hint below the field; no empty `default_value` |
| Settings raw toggle closure made language button borrows fragile | Replaced with `toggle_setting_row` molecule and `toggle_button` atoms |

## Atomic design architecture

```
crates/cs-app/src/
  ui/
    atoms.rs        Button, toggle chip, input shell, icon, status dot, eyebrow
    molecules.rs    Page header, section heading, form field, notice, empty state,
                    hint line, selectable format card, theme chip, toggle setting row, status label
    organisms.rs    Sidebar (slots for nav/recents/language), topbar, page surface, two-pane workspace
  app/
    mod.rs          State types + constructor (single ownership point)
    actions.rs      Controller actions (project, editor, conversion, history, themes, settings)
    shell.rs        Template: sidebar + topbar + active page slot
    welcome.rs      Page: open/create project
    documents.rs    Page: document list, editor, diagnostics
    convert.rs      Page: formats, theme, options, live status/results
    history.rs      Page: revisions, artifacts, warnings, restore/pin/delete
    themes.rs       Page: app themes + document themes gallery
    settings.rs     Page: language, editor prefs, retention, engine/tool paths
  theme.rs          AppTheme → GPUI Kit theme mapping
  util.rs           Non-UI helpers (labels, local timestamps, open in OS)
```

## Remaining design recommendations

1. **Typography**: the app currently uses the platform system font. Evaluate bundling one OFL UI
   font + one mono font for identical Linux/Windows/macOS metrics (adds ~200–400 KB).
2. **Editor chrome**: add subtle wrap toggle and a diagnostics gutter decoration (already supported
   by GPUI Kit editor) instead of only a top diagnostic summary.
3. **Convert page**: move warnings into a collapsible audit list and add a pre-flight checklist;
   keep logs collapsed until requested to reduce vertical noise.
4. **Themes**: add inline visual editor for custom tokens (with live contrast badges) and mark
   engine theme descriptions as English-only until localized engine metadata is available.
5. **Windows/macOS**: verify native titlebar insets and system font rendering; screenshots in this
   audit are Linux only.
6. **Accessibility**: add explicit roles/labels/tab order to custom-drawn atoms (`flat_button`,
   `toggle_button`, nav rows) and run AccessKit checks with Orca/VoiceOver/Narrator.
