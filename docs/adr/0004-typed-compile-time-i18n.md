# 0004 — Typed compile-time EN/ES i18n catalog

- Status: Accepted
- Date: 2026-12-20

## Context

The UI is bilingual English/Spanish from day one and should be ready to add locales without
scattered string keys or runtime missing-translation failures. Some dynamic strings need
formatting (counts, durations, byte sizes). The app must never hardcode user-visible text.

## Decision

Implement `cs-i18n` with:

- `Locale` enum (`En`, `Es`), `ALL`, `code()`, `native_name()`, `from_code()` (accepts region
  variants), `detect()` using `LC_ALL` > `LC_MESSAGES` > `LANG` with English fallback.
- A `catalog!` macro generating `Key` enum and an exhaustive `Key::text(locale, key)` match, so a
  missing language variant is a compile error.
- Helpers `t(locale, key)`, `t_args(...)` for formatting, plus byte/duration formatting.
- All `cs-app` UI strings come from `cs_i18n::Key`; tests verify key parity/non-empty content.
- `typos.toml` excludes the catalog file; `AGENTS.md` requires adding both `en` and `es`.

## Consequences

- Adding a string requires editing both variants; adding a locale requires extending `Locale` and
  the match arm (currently a small, explicit change).
- No runtime fallback text or missing-key bugs; lookups for static strings are zero-allocation.
- Spanish copy won't be spell-checked by `typos`; review copy manually.

## Alternatives considered

- Runtime JSON/TOML catalogs with string lookups: flexible but misses compile-time guarantees and
  permits drift.
- External i18n crate with fluent/ICU: heavier than needed for two locales and simpler strings.
