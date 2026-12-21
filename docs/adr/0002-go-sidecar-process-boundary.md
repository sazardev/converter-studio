# 0002 — Keep Go core untouched as pinned sidecar with typed CLI contracts

- Status: Accepted
- Date: 2026-12-20

## Context

The `go-pretty-converter` core already owns MDX parsing, validation/audit, theme metadata, and
PDF/EPUB/Kindle rendering (via Chrome/Calibre). The product needs to ship without modifying the
core. In-process embedding (FFI/cgo/Go plugin) would complicate cross-compilation and let engine
crashes take down the UI.

## Decision

Treat `pretty-converter` as a pinned external sidecar binary (`ENGINE_VERSION` = `v0.12.1`).

- Build/discover it via `scripts/build-engine.sh` and `cs_engine::Engine::discover` (override →
  `PRETTY_CONVERTER_BIN` → bundled → dev `target/engine` → `PATH`).
- Invoke with `Command` and `OsString` argument arrays, never a shell. Cancel kills the process
  tree (Unix process group, Windows `taskkill /T /F`).
- Use the existing CLI surface with typed wrappers: `build --json`, `analyze --json`,
  `format --json`, `init --json` (+ `init --bare`), `theme list/show/new/add`, `check --no-color`,
  `version`. Tolerant ANSI-stripping parsers cover the human-readable commands.
- Orchestrate multi-format conversion as one invocation per format for observable progress,
  durations, warnings, and cancellation boundaries.
- Pin behavior with `cs-engine/tests/contract.rs` against the real binary; bumping the engine
  requires updating `ENGINE_VERSION`, `scripts/build-engine.sh`, and contract tests together.

## Consequences

- No core changes are required; UI isolation from Chrome/Calibre crashes.
- Adding engine capabilities requires either an existing CLI flag or a core release first; do not
  invent global flags without contract fixtures.
- Contract tests skip if no binary is locally present; `CI_REQUIRE_ENGINE=1` enforces them in CI.
- `check` and `theme list` stay human-readable and parser-pinned until the core adds JSON modes.

## Alternatives considered

- FFI/cgo embedding: tight coupling, cross-compile pain, crash blast radius.
- Modifying core into a daemon/NDJSON stream: deferred until core offers richer progress; adapter
  seam is isolated in `cs-engine`.
