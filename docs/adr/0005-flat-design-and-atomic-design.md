# 0005 — Strict flat design language and atomic design in `cs-app`

- Status: Accepted
- Date: 2026-12-20

## Context

The product has an explicit visual identity: flat, no shadows, no gradients, no decorative
borders, no 3D. The initial UI grew into a single large `app.rs` mixing state, actions, and layout,
which made review and localization fixes risky. App themes must be swappable and contrast-checked.

## Decision

- Visual language is encoded in `cs-ui`: `AppTheme`/`AppColors` tokens, builtin Paper (light) and
  Ink (dark), custom theme store (`*.theme.json`, schema version 1), and `AppTheme::contrast_issues`
  enforcing WCAG AA text contrast (asserted for builtins in tests). Hierarchy comes from tonal
  surface steps, spacing, typography, and one accent; the `focus` token keeps keyboard focus
  visible.
- `cs-app` follows atomic design: `ui/atoms.rs` (single controls), `ui/molecules.rs` (small
  composites), `ui/organisms.rs` (shell blocks/slots), `app/shell.rs` (template), and
  `app/<page>.rs` (pages). State and constructor live in `app/mod.rs`; business actions live in
  `app/actions.rs`.
- Pages must not implement business logic or hardcode strings; visual changes are validated on a
  real build and recorded in `docs/DESIGN_AUDIT.md` with screenshots when relevant.

## Consequences

- A new visual need must first be solved with tokens/spacing/typography before proposing new
  treatments; shadows/gradients/borders/3D are not permitted.
- Custom themes can be user-authored, so validation and contrast checks are part of `cs-ui`, not
  just tests.
- Full AccessKit roles/labels and bundled fonts remain roadmap work; contributors should not
  assume they already exist.

## Alternatives considered

- Styling with borders/shadows for hierarchy: violates the product's visual language.
- Page-local widgets: caused duplication and inconsistent affordances before the split.
