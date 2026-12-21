export PATH := $(HOME)/.cargo/bin:$(PATH)
SHELL := /usr/bin/env bash
.DEFAULT_GOAL := help

.PHONY: help fmt fmt-check lint clippy test test-contract engine audit deny typos \
        check verify hooks run build build-release msi clean ci

help: ## Show available targets
	@awk 'BEGIN {FS = ":.*##"} /^[a-zA-Z_-]+:.*##/ {printf "  %-16s %s\n", $$1, $$2}' $(MAKEFILE_LIST)

fmt: ## Format all Rust code
	cargo fmt --all

fmt-check: ## Check formatting
	cargo fmt --all -- --check

clippy: ## Lint with clippy (-D warnings)
	cargo clippy --workspace --all-targets -- -D warnings

lint: fmt-check clippy typos ## Formatter + linter + spell check

typos: ## Spell check
	@command -v typos >/dev/null && typos --force-exclude || echo "typos not installed, skipping"

engine: ## Build pinned go-pretty-converter into target/engine
	./scripts/build-engine.sh

test: engine ## Run all tests (contract tests use the pinned engine)
	cargo test --workspace

test-contract: engine ## Run only engine contract tests
	cargo test -p cs-engine --test contract -- --nocapture

audit: ## Vulnerability audit
	@command -v cargo-audit >/dev/null && cargo audit || echo "cargo-audit not installed, skipping"

deny: ## License / advisory / ban check
	@command -v cargo-deny >/dev/null && cargo deny check || echo "cargo-deny not installed, skipping"

check: lint test audit deny ## Everything (single-machine full verification)

verify: check ## Alias for full verification

hooks: ## Install git hooks
	./scripts/install-hooks.sh

run: ## Run the desktop app
	cargo run -p cs-app

build: ## Debug build
	cargo build -p cs-app

build-release: ## Optimized release build
	cargo build -p cs-app --release

msi: ## Build Windows MSI installer (requires WiX v3 candle/light or WIX_BIN_DIR)
	./scripts/build-windows-msi.sh

ci: lint test audit deny ## CI-equivalent gate

clean: ## Remove build artifacts
	cargo clean
