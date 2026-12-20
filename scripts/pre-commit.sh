#!/usr/bin/env bash
# Fast gate before every commit: formatter, spell check, linter.
set -euo pipefail

ROOT="$(cd "$(dirname "${BASH_SOURCE[0]}")/.." && pwd)"
cd "$ROOT"
export PATH="$HOME/.cargo/bin:$PATH"

if ! command -v cargo >/dev/null 2>&1; then
    echo "pre-commit: cargo not found" >&2
    exit 1
fi

echo "pre-commit: cargo fmt --check"
cargo fmt --all -- --check

if command -v typos >/dev/null 2>&1; then
    echo "pre-commit: typos"
    typos --force-exclude
else
    echo "pre-commit: typos not installed, skipping spell check" >&2
fi

echo "pre-commit: cargo clippy (workspace, -D warnings)"
cargo clippy --workspace --all-targets -- -D warnings
