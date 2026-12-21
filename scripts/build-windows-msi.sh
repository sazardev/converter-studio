#!/usr/bin/env bash
# Build the branded, self-contained Windows MSI installer with WiX Toolset v3.
#
# Expected inputs (all overridable via environment):
#   VERSION     numeric SemVer X.Y.Z or X.Y.Z.W (default: workspace Cargo version)
#   APP_EXE     built converter-studio.exe
#   ENGINE_EXE  cross-built engine pretty-converter.exe
#   WIX_BIN_DIR directory containing candle(.exe), light(.exe) and WiX extensions
#   OUTPUT_DIR  output directory (default: <repo>/dist)
#   MSI_NAME    output file name (default: Converter-Studio-<version>-x64.msi)
set -euo pipefail

ROOT="$(cd "$(dirname "${BASH_SOURCE[0]}")/.." && pwd)"
cd "$ROOT"

VERSION="${VERSION:-$(awk -F'"' '/^version = "/ { print $2; exit }' "$ROOT/Cargo.toml")}"
VERSION="${VERSION#v}"
if [[ ! "$VERSION" =~ ^[0-9]+\.[0-9]+\.[0-9]+(\.[0-9]+)?$ ]]; then
    echo "msi: VERSION must be numeric SemVer X.Y.Z or X.Y.Z.W (got '$VERSION')" >&2
    exit 1
fi

APP_EXE="${APP_EXE:-$ROOT/target/x86_64-pc-windows-msvc/release/converter-studio.exe}"
ENGINE_EXE="${ENGINE_EXE:-$ROOT/target/engine/pretty-converter.exe}"
OUTPUT_DIR="${OUTPUT_DIR:-$ROOT/dist}"
MSI_NAME="${MSI_NAME:-Converter-Studio-${VERSION}-x64.msi}"

# Accept native Windows paths in WIX_BIN_DIR when running inside Git Bash.
if [[ -n "${WIX_BIN_DIR:-}" ]] && command -v cygpath >/dev/null 2>&1; then
    WIX_BIN_DIR="$(cygpath -u "$WIX_BIN_DIR")"
fi

for required in "$APP_EXE" "$ENGINE_EXE"; do
    if [[ ! -s "$required" ]]; then
        echo "msi: missing payload: $required" >&2
        exit 1
    fi
done

resolve_wix() {
    local name="$1"
    if [[ -n "${WIX_BIN_DIR:-}" ]]; then
        if [[ -x "$WIX_BIN_DIR/$name" ]]; then
            printf '%s\n' "$WIX_BIN_DIR/$name"
            return 0
        fi
        if [[ -x "$WIX_BIN_DIR/$name.exe" ]]; then
            printf '%s\n' "$WIX_BIN_DIR/$name.exe"
            return 0
        fi
    fi
    if command -v "$name" >/dev/null 2>&1; then
        command -v "$name"
        return 0
    fi
    if command -v "$name.exe" >/dev/null 2>&1; then
        command -v "$name.exe"
        return 0
    fi
    echo "msi: WiX tool '$name' not found (set WIX_BIN_DIR)" >&2
    return 1
}

CANDLE="$(resolve_wix candle)"
LIGHT="$(resolve_wix light)"

# Native WiX binaries on Windows need Windows-style paths; Git Bash has cygpath.
win_path() {
    if command -v cygpath >/dev/null 2>&1; then
        cygpath -w "$1"
    else
        printf '%s\n' "$1"
    fi
}

STAGE="$ROOT/target/msi/stage"
OBJ="$ROOT/target/msi/obj"
rm -rf -- "$STAGE" "$OBJ"
mkdir -p "$STAGE/engine" "$OBJ" "$OUTPUT_DIR"
cp -f -- "$APP_EXE" "$STAGE/converter-studio.exe"
cp -f -- "$ENGINE_EXE" "$STAGE/engine/pretty-converter.exe"
cp -f -- "$ROOT/LICENSE" "$STAGE/LICENSE.txt"

WXS="$(win_path "$ROOT/installer/windows/converter-studio.wxs")"
MSI_WIN="$(win_path "$OUTPUT_DIR/$MSI_NAME")"

CANDLE_ARGS=(
    -nologo
    -arch x64
    -ext WixUIExtension
    -ext WixUtilExtension
    "-dVersion=$VERSION"
    "-dAppExe=$(win_path "$STAGE/converter-studio.exe")"
    "-dEngineExe=$(win_path "$STAGE/engine/pretty-converter.exe")"
    "-dLicenseFile=$(win_path "$STAGE/LICENSE.txt")"
    "-dIconFile=$(win_path "$ROOT/assets/branding/converter-studio.ico")"
    "-dLicenseRtf=$(win_path "$ROOT/installer/windows/license.rtf")"
    "-dBannerBmp=$(win_path "$ROOT/installer/windows/banner.bmp")"
    "-dDialogBmp=$(win_path "$ROOT/installer/windows/dialog.bmp")"
    -out "$(win_path "$OBJ/converter-studio.wixobj")"
    "$WXS"
)

"$CANDLE" "${CANDLE_ARGS[@]}"

LIGHT_ARGS=(
    -nologo
    -ext WixUIExtension
    -ext WixUtilExtension
    -cultures:en-us
    -out "$MSI_WIN"
    "$(win_path "$OBJ/converter-studio.wixobj")"
)

"$LIGHT" "${LIGHT_ARGS[@]}"

if [[ ! -s "$OUTPUT_DIR/$MSI_NAME" ]]; then
    echo "msi: linker did not produce $OUTPUT_DIR/$MSI_NAME" >&2
    exit 1
fi

SIZE="$(du -h "$OUTPUT_DIR/$MSI_NAME" | cut -f1)"
echo "msi: $OUTPUT_DIR/$MSI_NAME ($SIZE)"
