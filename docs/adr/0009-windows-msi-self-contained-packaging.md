# 0009 — Self-contained per-user Windows MSI

- Status: Accepted
- Date: 2026-12-20

## Context

Converter Studio ships as a native Rust/GPUI executable plus a pinned Go
`pretty-converter` sidecar (`ENGINE_VERSION`, currently `v0.12.1`). The release
workflow already produced portable archives, but Windows users need a familiar
one-step installer with everything included: no Rust/Go toolchain, no separate
sidecar download, no VC++ redistributable, and no manual Start Menu setup.

The repository already owns Windows cross-building for the sidecar
(`ENGINE_GOOS=windows ENGINE_GOARCH=amd64 scripts/build-engine.sh`), flat
Paper/Ink brand tokens (`cs-ui`), and a `release.yml` tag/dispatch workflow.
`Engine::discover` also already looks for `engine/pretty-converter.exe` beside
the executable.

## Decision

- **WiX Toolset v3.14.1** drives the MSI (`candle`/`light`), pinned in
  `.github/workflows/release.yml` by the official WiX 3 release zip and SHA-256
  checksum. `installer/windows/converter-studio.wxs` defines the package and
  `scripts/build-windows-msi.sh` stages the payload and invokes the tools.
- **Per-user install without UAC** (`InstallScope="perUser"`, `Platform="x64"`)
  under `%LocalAppData%\Converter Studio` with an `engine\` subdirectory. Per-user
  components use HKCU registry key paths and `RemoveFolder` entries so Windows
  Installer ICE38/ICE64 validation passes. A stable `UpgradeCode` plus `MajorUpgrade` supports
  in-place upgrades; uninstall removes app files, the Start Menu shortcut and
  empty folders while leaving user notebooks/settings untouched.
- **Everything included**: `converter-studio.exe`, `engine\pretty-converter.exe`,
  `LICENSE.txt`, an embedded product icon, a Start Menu shortcut, ARP icon/help
  URLs, install-folder selection and a launch-on-finish checkbox. The product
  version comes from the workspace `Cargo.toml` version (`$(var.Version)`).
- **No runtime dependency on the VC++ redistributable**: `.cargo/config.toml`
  sets `-C target-feature=+crt-static` for `x86_64-pc-windows-msvc` so Windows
  release binaries link the MSVC CRT statically.
- **Flat Paper branding**: `assets/branding/` holds the SVG/PNG/multi-size ICO
  brand mark; `crates/cs-app/build.rs` embeds the ICO and version resource in the
  executable with `winresource` (Windows-only build dependency).
  `installer/windows/` holds branded 24-bit banner/dialog BMPs (493×58 and
  493×312) and an MIT license RTF for the stock `WixUI_InstallDir` flow.
- **Release artifact**: the Windows job builds the MSI after the portable zip as
  `converter-studio-windows-x86_64.msi` and `softprops/action-gh-release`
  uploads it beside the matrix archives. Chrome for PDF remains auto-downloaded
  by the engine on first use; Calibre remains optional for Kindle exports.

## Consequences

- Installing or running the app needs only Windows x64; no toolchain, sidecar
  fetch, or VC++ redistributable is required. Chrome/Calibre behavior stays
  engine-owned and documented in the installer notes/README.
- Installations are per-user; administrators who need all-users deployment can
  still use the portable zip or transform the MSI.
- The MSI is unsigned until Authenticode credentials are added to CI, so
  SmartScreen may warn on first download; WiX validation runs on the Windows
  runner and the script can be exercised locally with Wine for table/payload
  checks.
- The installer UI is English (stock WixUI localization); adding EN/ES locale
  transforms is follow-up work. `winresource` requires `rc.exe` on native
  Windows builds (present on GitHub runners with the MSVC toolchain).

## Alternatives considered

- **NSIS** — smaller/flexible scripting, but users requested MSI and it does not
  provide Windows Installer upgrade/ARP behavior out of the box.
- **cargo-wix / cargo-packager** — Rust wrappers around WiX; extra build-time
  installation and less direct control over the branded per-user WXS, so the
  build script invokes WiX directly instead.
- **WiX v4+ .NET tool** — newer but not officially supported outside Windows and
  needs extension/EULA provisioning; classic WiX 3.14.1 is a self-contained zip
  that can be checksum-pinned in CI.
- **Per-machine `Program Files` install** — requires UAC on every install and
  complicates clean per-user upgrades; rejected for a small writer desktop app.
- **Bundling Chrome/Calibre** — hundreds of MB and licensing/maintenance burden;
  the engine's existing detection and Chrome auto-download already removes
  manual dependency setup.
