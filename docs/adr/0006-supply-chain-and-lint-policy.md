# 0006 — Pinned GPUI Kit, forbidden unsafe, audit/deny gates

- Status: Accepted
- Date: 2026-12-20

## Context

GPUI is pre-1.0; minor releases changed behavior and its dependency graph brings unmaintained
transitive advisories and large optional grammar bundles. The project wants a lean dependency
surface, no `unsafe`, and enforced supply-chain checks across local hooks and CI.

## Decision

- Pin `gpui-kit = "=1.0.0"` exactly, enabling only the Tree-sitter grammar features actually used
  (Markdown, Markdown inline, YAML, Rust, Go, JS, Bash).
- Workspace lints: `unsafe_code = "forbid"`, `unused_must_use = "deny"`,
  `missing_debug_implementations = "warn"`, clippy `all/perf/suspicious`, and warnings for
  `unwrap_used`/`expect_used`/`dbg_macro`/`todo` (tests may locally allow unwrap/expect).
- Supply chain gates: `cargo audit` + `cargo deny check` via pre-push and CI; `deny.toml` enforces
  license allowlist, wildcard bans, crates.io-only sources. The six known unmaintained transitive
  GPUI advisories are ignored with explicit reasons and re-reviewed on every GPUI Kit bump.
- Hooks call `scripts/pre-commit.sh` (fmt, typos, clippy `-D warnings`) and
  `scripts/pre-push.sh` (pre-commit + engine + workspace tests + deny + audit); CI also runs
  `bash -n` + `shellcheck` on scripts/hooks.
- `Cargo.lock` is committed; never hand-edit it.

## Consequences

- Any dependency addition is visible and must justify value; wildcard requirements fail `deny`.
- Upgrading GPUI Kit is a deliberate task: review transitive advisories/lints, grammar features,
  and contract tests together.
- Contributions must avoid `.unwrap()`/`.expect()` outside tests and cannot introduce `unsafe`.

## Alternatives considered

- Floating GPUI ranges: faster updates but breaks builds/behavior without warning.
- Ignoring all advisories globally: hides unmaintained dependencies without accountability.
