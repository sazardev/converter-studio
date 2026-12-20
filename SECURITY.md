# Security

## Trust model

Converter Studio delegates MDX parsing and rendering to `go-pretty-converter`. MDX passes raw HTML
through and components do not escape inner content, so a malicious `.mdx` can execute scripts in
headless Chrome during PDF builds. The engine blocks network access by default; "Allow network fonts"
is an explicit opt-in and the UI shows a trust warning before conversions.

Only open and convert projects you trust.

## Process boundary

- The engine is a separate `pretty-converter` process invoked with `Command` argument arrays; no shell
  interpolation is used.
- Cancellation kills the whole process tree (Unix process groups, Windows `taskkill /T /F`).
- Document read/write/rename/delete operations are constrained to the configured source directory and
  only accept `.md`, `.mdx`, and `.txt`.
- Deletions move files to `.pretty-converter/trash/` instead of hard-deleting them.

## Supply chain

- `cargo-audit` and `cargo-deny` run in pre-push and CI.
- Six unmaintained transitive advisories inherited from GPUI Kit 1.0.0 (`paste`, `ttf-parser`,
  `unsafe-libyaml`, `zbus_names`, `zvariant`, `zvariant_derive`) have no safe upgrade; each is
  documented with a reason in `deny.toml` and must be re-reviewed on every GPUI Kit update.
- `unsafe` is forbidden in workspace code (`unsafe_code = "forbid"`).

## Reporting

Open a private security advisory or contact the maintainer via GitHub before public disclosure.
