# RFC 0085: Canvas Workbench Overlay and Input Ergonomics

- Status: Accepted
- Created: 2026-12-23

## Summary

Address four concrete ergonomics and performance gaps discovered while building
`diagram-desktop` (a Dioxus 0.7 Desktop engineering-diagram studio) on
`dioxus-shadcn` 0.9.0 (`FB-diagram-001`, `FB-diagram-002`, `FB-diagram-003`,
and `FB-diagram-005`). All changes remain 100% source-compatible with existing
call sites and land identically across the crate, CLI source-copy templates,
docs, and tests.

## Current State

Observed against `v0.9.0` during `diagram-desktop` Stage 2 development:

- **FB-diagram-001, `ContextMenuContent` lacks a programmatic `anchor_point`
  prop and menu scripts lack `removedNodes` guards on `MutationObserver`.**
  When a canvas lives inside an `overflow-hidden` `ResizablePanel` and a CSS
  `transform: matrix(...)` viewport container, context menus must be mounted
  outside the panel/transform hierarchy and opened from viewport coordinates
  reported by a pointer controller. `PopoverContent` added virtual
  `anchor_rect` in RFC 0084, but `ContextMenuContent` still reads only
  `ContextMenuTrigger`'s internal `point` signal and cannot reposition live on
  updated `(x, y)` points. Meanwhile, `context_menu_key_script` and
  `menubar_script` inspect `!el.isConnected` on every `document.documentElement`
  `childList` mutation without checking `records.some((r) => r.removedNodes.length > 0)`.
- **FB-diagram-002, `NumberInput` hardcodes `h-10`/`w-10` and lacks
  `on_value_commit`.**
  Dense desktop property inspectors align compact controls at 28–32px
  (`ButtonSize::Xs`/`Sm`, `InputSize::Sm`, `NativeSelectSize::Sm`), whereas
  `NumberInput` hardcodes `h-10` and `w-10` buttons. Furthermore, `NumberInput`
  only emits `on_value_change` on every complete typed number, lacking a
  discrete commit callback (`on_value_commit`, analogous to `Slider` and
  `ResizableHandle`) for single-step Undo/Redo history recording.
- **FB-diagram-003, `Command` filtering supports substring matching only.**
  `command_matches` checks substring containment, so common workbench
  abbreviations (such as `"expng"` for `"Export PNG"` or `"edark"` for
  `"Editorial Dark"`) fail to match.
- **FB-diagram-005, several frequently tested parts do not forward
  `..attributes`.**
  `ContextMenuContent`, `ContextMenuItem`, `Command`, `CommandItem`, and
  `Badge` do not accept extra HTML/ARIA/test attributes (`data-testid`, custom
  `data-*`), forcing downstream apps to wrap them in extra elements.

## Decision

- **FB-diagram-001.**
  - Add `#[props(default)] anchor_point: Option<(f64, f64)>` to
    `ContextMenuContent`, overriding `ContextMenuTrigger`'s internal point when
    `Some((x, y))` is passed.
  - Extend `anchored_overlay_script` and `use_anchored_overlay` to accept live
    2-element `[x, y]` point updates while open alongside existing 4-element
    `[left, top, width, height]` virtual rect updates.
  - Add `records.some((record) => record.removedNodes.length > 0)` guards to
    `context_menu_key_script` and `menubar_script`.
- **FB-diagram-002.**
  - Add `NumberInputSize` (`Xs`, `Sm`, `Md` default) and
    `number_input_sized_class`, keeping `NumberInputSize::Md` identical to
    `number_input_class`.
  - Add `#[props(default)] on_value_commit: Option<EventHandler<f64>>` invoked
    on step button clicks, `ArrowUp`/`ArrowDown`/`Home`/`End`, `Enter`, and
    `blur` after clamping and rounding (not mid-keystroke in `oninput`).
- **FB-diagram-003.**
  - Keep `command_matches` unchanged for backwards compatibility and add
    zero-dependency `command_fuzzy_score(label, query) -> Option<u32>` and
    `command_fuzzy_matches(label, query) -> bool`, rewarding exact matches,
    prefixes, consecutive runs, and word-boundary hits.
- **FB-diagram-005.**
  - Forward `#[props(extends = GlobalAttributes, extends = ...)] attributes: Vec<Attribute>`
    on `ContextMenuContent`, `ContextMenuItem`, `Command`, `CommandItem`, and
    `Badge`.

Every crate edit is mirrored identically in `crates/dioxus-shadcn-cli/templates/`
and covered by unit, SSR, and parity tests.

## Validation

- Unit and SSR tests covering:
  - `anchored_overlay`: live `[x, y]` and `[left, top, width, height]` update
    branches and observer filter guard.
  - `context_menu` & `menubar`: programmatic `anchor_point`, `..attributes`
    forwarding, and `removedNodes.length > 0` observer guards.
  - `number_input`: `NumberInputSize::{Xs, Sm, Md}` class helpers, SSR
    compact button/field sizing, and `on_value_commit` prop.
  - `command`: `command_fuzzy_score` / `command_fuzzy_matches` ranking
    invariants (exact > prefix > scattered, abbreviations, non-matches) and
    `..attributes` forwarding.
  - `badge`: `..attributes` forwarding.
- Full repository verification: `cargo fmt --all -- --check`,
  `cargo clippy --workspace --all-targets --all-features -- -D warnings`,
  `cargo test --workspace --all-features`,
  `cargo test -p dioxus-shadcn-cli --test registry`,
  `cargo test -p dioxus-shadcn-cli --test template_parity`,
  `./scripts/generated-fixture-smoke.sh`, and `npm run verify`.
