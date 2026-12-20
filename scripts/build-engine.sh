#!/usr/bin/env bash
# Build (or install) the pinned go-pretty-converter sidecar into target/engine.
#
# Resolution order:
#   1. PRETTY_CONVERTER_BIN already points to an executable -> reuse it.
#   2. Sibling checkout ../go-pretty-converter -> build from source.
#   3. `go install module@<engine-version>` -> build from the Go module proxy.
#
# Optional cross-compilation for release packaging:
#   ENGINE_GOOS=darwin ENGINE_GOARCH=arm64 ./scripts/build-engine.sh
set -euo pipefail

ROOT="$(cd "$(dirname "${BASH_SOURCE[0]}")/.." && pwd)"
VERSION_FILE="$ROOT/ENGINE_VERSION"
VERSION="$(grep -v '^#' "$VERSION_FILE" | tr -d '[:space:]')"
OUT_DIR="$ROOT/target/engine"

TARGET_GOOS="${ENGINE_GOOS:-}"
TARGET_GOARCH="${ENGINE_GOARCH:-}"
HOST_OS="$(uname -s)"
if [[ -n "$TARGET_GOOS" ]]; then
    EFFECTIVE_GOOS="$TARGET_GOOS"
else
    case "$HOST_OS" in
        MINGW* | MSYS* | CYGWIN* | Windows_NT) EFFECTIVE_GOOS="windows" ;;
        Darwin*) EFFECTIVE_GOOS="darwin" ;;
        *) EFFECTIVE_GOOS="linux" ;;
    esac
fi
EXE=""
[[ "$EFFECTIVE_GOOS" == "windows" ]] && EXE=".exe"
OUT="$OUT_DIR/pretty-converter$EXE"

mkdir -p "$OUT_DIR"

if [[ -n "${PRETTY_CONVERTER_BIN:-}" && -x "${PRETTY_CONVERTER_BIN}" && -z "$TARGET_GOOS" ]]; then
    echo "engine: reusing PRETTY_CONVERTER_BIN=$PRETTY_CONVERTER_BIN"
    exit 0
fi

if ! command -v go >/dev/null 2>&1; then
    echo "engine: go is not installed; set PRETTY_CONVERTER_BIN to an existing binary" >&2
    exit 1
fi

if [[ -n "$TARGET_GOOS" ]]; then
    export GOOS="$TARGET_GOOS"
fi
if [[ -n "$TARGET_GOARCH" ]]; then
    export GOARCH="$TARGET_GOARCH"
fi

HOST_GOOS="$(go env GOHOSTOS)"
HOST_GOARCH="$(go env GOHOSTARCH)"
TARGET_ARCH="${TARGET_GOARCH:-$HOST_GOARCH}"
CROSS=0
if [[ "$EFFECTIVE_GOOS" != "$HOST_GOOS" || "$TARGET_ARCH" != "$HOST_GOARCH" ]]; then
    CROSS=1
fi

CORE_DIR="${ENGINE_CORE_DIR:-$ROOT/../go-pretty-converter}"
if [[ -d "$CORE_DIR/cmd/pretty-converter" && -z "$TARGET_GOOS" ]]; then
    echo "engine: building $VERSION from $CORE_DIR"
    (
        cd "$CORE_DIR"
        CGO_ENABLED=0 go build -trimpath \
            -ldflags "-s -w -X github.com/sazardev/go-pretty-converter/version.Version=${VERSION#v}" \
            -o "$OUT" ./cmd/pretty-converter
    )
elif [[ "$CROSS" -eq 1 ]]; then
    # `go install` refuses GOBIN when cross-compiling; install to GOPATH/bin
    # for the target platform and copy the binary into target/engine.
    echo "engine: cross-installing $VERSION via go install (${EFFECTIVE_GOOS}/${TARGET_ARCH})"
    unset GOBIN
    CGO_ENABLED=0 go install \
        "github.com/sazardev/go-pretty-converter/cmd/pretty-converter@${VERSION}"
    # Go cross-installs under $GOPATH/bin/<goos>_<goarch>/.
    GO_BIN="$(go env GOPATH)/bin/${EFFECTIVE_GOOS}_${TARGET_ARCH}/pretty-converter${EXE}"
    if [[ ! -f "$GO_BIN" ]]; then
        GO_BIN="$(go env GOPATH)/bin/pretty-converter${EXE}"
    fi
    cp "$GO_BIN" "$OUT"
else
    echo "engine: installing $VERSION via go install (${EFFECTIVE_GOOS}/${TARGET_ARCH})"
    GOBIN="$OUT_DIR" CGO_ENABLED=0 go install \
        "github.com/sazardev/go-pretty-converter/cmd/pretty-converter@${VERSION}"
fi

chmod +x "$OUT" 2>/dev/null || true
echo "engine: $OUT ($("$OUT" version 2>/dev/null || echo unknown))"
