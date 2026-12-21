# 0007 — Atomic writes, source-directory containment, trash-instead-of-delete

- Status: Accepted
- Date: 2026-12-20

## Context

The app writes user-authored documents, project config, settings, custom themes, and artifact
blobs. Partial writes can corrupt user data; path inputs from UI or symlink-like traversal could
escape the project; deletions should be recoverable. The engine may run arbitrary MDX through
Chrome, so document operations must be conservative.

## Decision

- Use `cs_domain::atomic_write` (temp file + fsync + rename) for config, documents, settings,
  themes, and artifact blobs.
- Enforce lexical path containment: document reads/writes/renames/deletes must normalize to paths
  inside the configured source directory; project-scoped files must stay inside the project root.
  Only `.md`, `.mdx`, `.txt` are accepted; renames keep the same directory and supported
  extensions and reject separators/`..`/existing targets.
- Deletions of documents move to `.pretty-converter/trash/<nanos>-<filename>` instead of hard
  deleting. UI deletes use a two-step confirmation.
- Frontmatter rewrites preserve body text and unknown keys; config YAML preserves unknown keys at
  top-level and nested sections.
- Corrupt `settings.json` is backed up as `settings.json.bak` and defaults are returned.
- App themes cannot shadow builtin names.

## Consequences

- Validation must live in the domain layer (`Project`, `Config`, `Frontmatter`, `Settings`) rather
  than only in UI code.
- Writes create missing parent directories only where the domain permits; missing document parent
  directories are rejected for new saves.
- Trash grows until manually cleaned; there is no automatic trash pruning yet.

## Alternatives considered

- Direct `fs::write` with UI-side checks: risks partial files and bypass via other callers.
- Hard delete with OS trash integration: platform-specific and harder to test consistently.
