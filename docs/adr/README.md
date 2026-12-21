# Architecture Decision Records

Lightweight ADRs capture decisions that shape the repo and are expensive to reverse. Read the
relevant ADR before changing architecture, dependencies, persistence formats, or process
boundaries.

## Process

- Format: `NNNN-title-with-dashes.md` in this directory. One decision per record.
- Status values: `Proposed`, `Accepted`, `Superseded by ADR-NNNN`, `Deprecated`.
- Never rewrite accepted history silently; add a superseding ADR and update the index.
- An ADR is warranted when a change affects crate boundaries, the engine contract, persistence
  on disk, security/trust model, visual system rules, or pinned supply-chain policy.

## Template

```markdown
# NNNN — Title

- Status: Proposed | Accepted | Superseded by ADR-XXXX
- Date: YYYY-MM-DD

## Context
What forces are at play; constraints verified in the repo.

## Decision
The chosen approach, concretely.

## Consequences
Positive, negative, follow-ups, and what must stay true.

## Alternatives considered
Options rejected and why.
```

## Index

| ADR | Decision | Status |
| --- | --- | --- |
| [0001](0001-rust-gpui-and-workspace-boundaries.md) | Rust + GPUI Kit desktop app with layered workspace crates | Accepted |
| [0002](0002-go-sidecar-process-boundary.md) | Keep Go core untouched as pinned sidecar with typed CLI contracts | Accepted |
| [0003](0003-project-metadata-sqlite-and-artifacts.md) | Project-local `.pretty-converter` metadata, SQLite history, content-addressed artifacts | Accepted |
| [0004](0004-typed-compile-time-i18n.md) | Typed compile-time EN/ES i18n catalog | Accepted |
| [0005](0005-flat-design-and-atomic-design.md) | Strict flat design language and atomic design in `cs-app` | Accepted |
| [0006](0006-supply-chain-and-lint-policy.md) | Pinned GPUI Kit, forbidden unsafe, audit/deny gates | Accepted |
| [0007](0007-atomic-writes-and-path-safety.md) | Atomic writes, source-directory containment, trash-instead-of-delete | Accepted |
| [0008](0008-local-memory-explorer-doctor-omarchy.md) | Local session/draft memory, custom explorer + folder adoption, Doctor fixes, Omarchy theme inheritance | Accepted |
| [0009](0009-windows-msi-self-contained-packaging.md) | Self-contained per-user Windows MSI with bundled sidecar, static CRT and branded WixUI | Accepted |
