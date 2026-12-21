# 0003 — Project-local `.pretty-converter` metadata, SQLite history, content-addressed artifacts

- Status: Accepted
- Date: 2026-12-20

## Context

Projects are plain folders with `go-pretty-converter.yml` and source MDX. The app needs durable
per-project export history, revisions, warnings, config snapshots, and outputs without polluting
the book source tree or storing blobs multiple times. History must support pinning, deletion with
cleanup, config restore, retention limits, and future exact re-export.

## Decision

Keep all app-managed project state under `<project>/.pretty-converter/`:

- `history.sqlite` — SQLite with WAL, `synchronous=NORMAL`, foreign keys, `user_version = 1`,
  tables `revisions` and `artifacts` (unique `(revision_id, format)`), cascade delete.
- `artifacts/<sha256>.<ext>` — content-addressed output blobs, written atomically and deduplicated.
- `trash/<nanos>-<filename>` — removed documents moved here, never hard-deleted.

Record one numbered revision per conversion attempt (success/failed/cancelled) with config
snapshot text and per-source-file SHA-256 manifest. Delete/prune removes unreferenced blobs; pinned
revisions are exempt from pruning (`history_max_versions` default 30, presets 10/30/100).

## Consequences

- History travels with the project folder and stays out of git via `.gitignore`.
- Exact historical re-export needs stored source snapshots, which are not implemented yet; the
  manifest records what existed but not file bytes.
- Schema changes require a migration pass and contract/tests; `user_version = 1` is current.
- Restoring config writes the snapshot over project config atomically; restoring an artifact copies
  bytes out of the blob store.
- Deleting/pruning must keep blob cleanup consistent with `artifacts` rows.

## Alternatives considered

- Global history DB in user data dir: loses portability when moving projects.
- Storing outputs next to source or in git: noise, duplication, accidental commits.
- Plain JSON files per revision: simpler, but weaker queries/atomicity and cleanup bookkeeping than
  SQLite.
