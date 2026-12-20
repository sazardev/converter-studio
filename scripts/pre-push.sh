#!/usr/bin/env bash
# Full gate before pushing: hooks + tests + contract tests + supply-chain checks.
set -euo pipefail

ROOT="$(cd "$(dirname "${BASH_SOURCE[0]}")/.." && pwd)"
cd "$ROOT"
export PATH="$HOME/.cargo/bin:$PATH"

"$ROOT/scripts/pre-commit.sh"

echo "pre-push: building pinned engine sidecar"
"$ROOT/scripts/build-engine.sh"

echo "pre-push: cargo test --workspace"
cargo test --workspace

if command -v cargo-deny >/dev/null 2>&1; then
    echo "pre-push: cargo deny check"
    cargo deny check
else
    echo "pre-push: cargo-deny not installed, skipping" >&2
fi

if command -v cargo-audit >/dev/null 2>&1; then
    echo "pre-push: cargo audit"
    cargo audit
else
    echo "pre-push: cargo-audit not installed, skipping" >&2
fi
