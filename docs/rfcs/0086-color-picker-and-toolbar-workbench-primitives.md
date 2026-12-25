# RFC 0086: Color Picker and Toolbar Workbench Primitives

- Status: Accepted
- Created: 2026-12-24

## Summary

Add two general-purpose, accessible workbench primitives (`ColorPicker` /
`ColorSwatch` and `Toolbar` / `ToolbarGroup` / `ToolbarButton` / `ToolbarToggle`
/ `ToolbarSeparator`) driven by repeated real-world consumers in
`diagram-desktop` (`FB-diagram-004`). Both components follow `dioxus-shadcn`
token semantics, Touch Density (RFC 0078), Template Parity (RFC 0066), User
Class Overrides (RFC 0076), and zero-`'unsafe-eval'` CSP (RFC 0080).

## Motivation

Desktop studios, theme editors, design tools, and settings panels repeatedly
hand-roll two foundational UI patterns:

1. **Compact Hex + Swatch Color Picking (`ColorPicker` & `ColorSwatch`)**:
   Applications need a controlled hex color field paired with a native
   `<input type="color">` swatch trigger and optional labeled preset swatches.
   Like `NumberInput` (RFC 0085), color pickers require live `on_value_change`
   previews while typing or dragging in the OS color dialog, plus a discrete
   `on_value_commit` callback on preset click, native picker `change`, `Enter`,
   or `blur` so apps can record a single Undo/Redo snapshot.
2. **Accessible Composite Action Bar (`Toolbar`)**:
   Floating canvas controls, editor formatting bars, and inspector action rows
   require a WAI-ARIA `role="toolbar"` container that collapses its buttons and
   toggles into a single Tab stop with arrow-key roving focus across groups,
   `Home`/`End` jumps, RTL mirroring, and distinct action (`ToolbarButton`, no
   `aria-pressed`) versus toggle (`ToolbarToggle`, `aria-pressed="true|false"`)
   semantics.

## Decision

- **`color-picker` (Forms)**:
  - Pure helper `normalize_hex_color(raw: &str) -> Option<String>` normalizing
    trimmed `#RGB` and `#RRGGBB` inputs into canonical uppercase `#RRGGBB`.
  - `ColorPickerSize` (`Sm` 32px for dense inspector rails; `Md` 40px default).
  - `ColorSwatchOption` (`label`, `value`) and standalone `ColorSwatch` button
    with `aria-pressed`, semantic ring styling, Touch Density support, and
    `..attributes` forwarding.
  - `ColorPicker` combining a native `<input type="color">` trigger, a typed hex
    `<input type="text">` that preserves incomplete drafts while typing,
    automatic `aria-invalid` marking for malformed hex input, optional preset
    swatches, `allow_empty` clearing, and separate `on_value_change` /
    `on_value_commit` callbacks.
- **`toolbar` (Actions)**:
  - Reuses the existing CSP-safe `roving_group` runtime (`use_roving_group`) and
    `NavigationOrientation` (`Horizontal` default, `Vertical`, `Both`).
  - Provides `Toolbar` (`role="toolbar"`, `aria-orientation`, `data-orientation`,
    single roving Tab stop), `ToolbarGroup` (`role="group"`), `ToolbarButton`
    (action button without `aria-pressed`), `ToolbarToggle` (`aria-pressed`
    toggle button), and `ToolbarSeparator` (`role="separator"` with perpendicular
    `aria-orientation`).

## Validation

- Unit and SSR tests covering hex normalization (`#RGB`, `#RRGGBB`, invalid
  inputs), `ColorPickerSize::{Sm, Md}`, `ColorSwatch` pressed/attributes,
  `ColorPicker` invalid state and swatches, and `Toolbar` ARIA roles,
  orientations, roving-group attributes, action vs. toggle `aria-pressed`, and
  separator orientation.
- Full repository checks: `cargo fmt --all -- --check`,
  `cargo clippy --workspace --all-targets --all-features -- -D warnings`,
  `cargo test --workspace --all-features`,
  `cargo test -p dioxus-shadcn-cli --test registry`,
  `cargo test -p dioxus-shadcn-cli --test template_parity`,
  `./scripts/feature-check.sh`, `./scripts/generated-fixture-smoke.sh`, and
  `npm run verify`.
