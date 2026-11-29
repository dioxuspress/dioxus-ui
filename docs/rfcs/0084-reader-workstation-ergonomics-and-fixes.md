# RFC 0084: Reader Workstation Ergonomics and Fixes

- Status: Accepted
- Created: 2026-11-29

## Summary

Address six concrete defects and ergonomics gaps discovered while building
`folio-reader` (a macOS-first Dioxus 0.7 Desktop EPUB reader and annotation
workstation) on `dioxus-shadcn` 0.8.0 and `dxui` 0.8.0 in source-copy mode
(`FB-reader-01` to `FB-reader-06`). All changes keep existing RSX call sites
source-compatible and land across the crate, CLI source-copy templates, docs,
and test suite.

## Current State

Observed against `v0.8.0` (`dioxus-shadcn` 0.8.0 + `dxui` 0.8.0) during
`folio-reader` development:

- **FB-reader-01, `PopoverContent` / `anchored_overlay` cannot anchor to a
  virtual viewport rectangle or reposition while open.**
  `PopoverContent` (`crates/dioxus-shadcn/src/popover.rs`) hardcodes
  `anchor_id: Some(root.trigger_id())`, and `AnchoredPlacement`
  (`crates/dioxus-shadcn/src/anchored_overlay.rs`) only supports a DOM
  `anchor_id` or a zero-size `anchor_point: Option<(f64, f64)>`. Floating
  selection toolbars (such as text-highlight popovers anchored to
  `Range.getBoundingClientRect()`) have no DOM trigger element and need the
  full `(left, top, width, height)` box so flip, alignment, and
  `--dxui-anchor-width` work accurately. In addition, `use_anchored_overlay`
  early-returns whenever `open` stays `true`, so moving a text selection while
  the popover is already open leaves the overlay pinned to the previous rect;
  meanwhile its `MutationObserver` on `document.documentElement` runs its
  callback on unrelated DOM insertions.
- **FB-reader-02, `Tree` / `TreeItem` couples row selection to branch
  expand/collapse.**
  In `crates/dioxus-shadcn/src/tree.rs`, clicking anywhere on a branch
  `TreeItem` row both selects the item and toggles its expanded state. In
  document outlines and EPUB tables of contents, clicking a parent chapter
  title should navigate/select that chapter without unexpectedly collapsing
  its subchapters, while clicking the chevron should expand or collapse the
  branch without changing the selected item.
- **FB-reader-03, `ResizableHandle` lacks a commit callback and wakes its
  disconnect observer on pure DOM insertions.**
  RFC 0083 (`FB-studio-05`) added `on_value_commit` and a `removedNodes`
  guard to `Slider` and `RangeSlider`, but `ResizableHandle`
  (`crates/dioxus-shadcn/src/resizable.rs`) still emits only continuous
  `on_resize` deltas on every `pointermove` without a pointer-release /
  keyboard commit callback (`on_resize_commit`) for persisting layout splits
  or recording undo entries. Its `MutationObserver` on
  `document.documentElement` also checks `!handle.isConnected` on every
  `childList` mutation even when `removedNodes` is empty.
- **FB-reader-04, `dxui init` runs online `cargo metadata` even in
  source-copy apps.**
  In `crates/dioxus-shadcn-cli/src/main.rs`, `crate_sources` runs
  `cargo metadata --format-version 1 --manifest-path Cargo.toml`
  unconditionally whenever `Cargo.toml` exists. In a freshly scaffolded
  source-copy app whose `Cargo.toml` does not declare `dioxus-shadcn` (or
  before `Cargo.lock` / `src/main.rs` exist, or in an offline environment),
  `cargo metadata` attempts crates.io resolution or fails on missing targets
  and aborts `dxui init`.
- **FB-reader-05, generated source-copy templates trigger
  `clippy::collapsible_if` on Rust 1.100 (Edition 2024).**
  When a consumer app runs `cargo clippy -- -D warnings` on Rust 1.100 with
  `edition = "2024"`, nested `if` / `if let` blocks inside copied templates
  (`dialog_labels.rs`, `slider.rs`, `resizable.rs`) fail with
  `clippy::collapsible_if`, forcing downstream apps to suppress Clippy lints
  on generated UI code.
- **FB-reader-06, `class_merge` logs routine overrides and no-op identical
  tokens at `DEBUG` level.**
  In `crates/dioxus-shadcn-core/src/class_merge.rs` (and its CLI template),
  `merge_classes` calls `tracing::debug!` on every replaced component class,
  including routine layout overrides (`p-4` replaces `p-6`) and identical
  no-op tokens (`w-72` replaces `w-72`, `h-full` replaces `h-full`). Because
  `dx serve` enables `DEBUG` tracing by default, apps log 20+ noisy startup
  lines on first render, drowning out genuinely actionable unclassified-token
  warnings.

## Decision

- **FB-reader-01.**
  - Add `pub anchor_rect: Option<(f64, f64, f64, f64)>` (`(left, top, width,
    height)` in viewport coordinates) to `AnchoredPlacement` (existing callers
    in `tooltip.rs`, `context_menu.rs`, `menu_sub.rs`, and `dropdown.rs` pass
    `anchor_rect: None`).
  - Add `#[props(default)] anchor_rect: Option<(f64, f64, f64, f64)>` to
    `PopoverContent`. When `anchor_rect.is_some()`, `PopoverContent` passes
    `anchor_id: None` so the virtual rectangle acts as the anchor.
  - Extend `anchored_overlay_script` to accept `[scopeId, anchorId,
    preferredSide, align, offset, point, rect]`, compute the anchor box from
    `anchor` -> `currentRect` -> `point`, and keep a receive loop while open
    that updates `currentRect` and re-runs `place()` on incoming
    `[left, top, width, height]` messages.
  - In `use_anchored_overlay`, retain the active `Rc<Script>` and last sent
    `anchor_rect` across renders; when `open` remains `true` and `anchor_rect`
    changes, stream the new `[left, top, width, height]` directly without
    tearing down listeners.
  - Short-circuit `anchored_overlay_script`'s `MutationObserver` callback
    unless `records.some((r) => r.type === "attributes" || r.removedNodes.length > 0)`.
- **FB-reader-02.**
  - Add `#[props(default = true)] toggle_on_select: bool` to `Tree` and store
    it in `TreeContext` (default `true` preserves existing behavior).
  - In `TreeItem`, wrap the branch chevron SVG in a dedicated click target
    (`data-dxui-tree-chevron`) that calls `event.stop_propagation()` and
    toggles expansion without modifying selection (unless `disabled`).
  - On row click, always select the item (unless `disabled`), and toggle
    branch expansion only when `branch && context.toggle_on_select`.
- **FB-reader-03.**
  - Add `#[props(default)] on_resize_commit: Option<EventHandler<f64>>` to
    `ResizableHandle`, matching `Slider` / `RangeSlider` from RFC 0083.
  - Update `resizable_handle_script` to emit `["change", target]` on
    `pointermove` and `["commit", lastTarget]` on `pointerup` /
    `pointercancel` when a drag occurred. On keyboard resize (`Arrow*`,
    `Home`, `End`), invoke `on_resize_commit` with the clamped target value
    after `on_resize` when `delta != 0.0`.
  - Guard `resizable_handle_script`'s `MutationObserver` callback with
    `records.some((r) => r.removedNodes.length > 0) && !handle.isConnected`.
- **FB-reader-04.**
  - Before invoking full `cargo metadata` in `crate_sources`, check whether
    the local manifest (and workspace members, via parsed `Cargo.toml` or
    `cargo metadata --format-version 1 --no-deps --offline`) declares a
    `dioxus-shadcn` dependency (or whether an existing `Cargo.lock` references
    `dioxus-shadcn`).
  - When `dioxus-shadcn` is absent, return `Ok(Vec::new())` immediately so
    `dxui init` succeeds offline and in freshly scaffolded source-copy repos
    without requiring `src/main.rs` or network access. When `dioxus-shadcn` is
    declared, keep strict resolution and error reporting so stale `@source`
    lines are never silently retained.
- **FB-reader-05.**
  - Collapse nested `if` / `if let` chains in `dialog_labels.rs`, `slider.rs`,
    `resizable.rs` (both crate sources and CLI templates, compatible with the
    workspace MSRV `1.88` where `let_chains` is stable) so source-copy
    projects pass `cargo clippy -- -D warnings` on Rust 1.100 / Edition 2024
    without per-file lint suppressions.
- **FB-reader-06.**
  - In `merge_classes`, skip diagnostic logging when `*replacement == *token`
    (identical no-op tokens).
  - Emit distinct utility replacements at `tracing::trace!` so routine
    overrides do not flood `dx serve` debug output.
  - Reserve `tracing::debug!` strictly for unclassified user tokens that
    cannot replace any component utility.

Every crate change lands in its CLI source-copy template, docs page, and tests
in the same milestone.

## Validation

- Unit and SSR tests (each failing before its fix):
  - `Popover` / `anchored_overlay`: SSR `PopoverContent { anchor_rect: Some((120.0, 240.0, 80.0, 20.0)) }`
    renders open content without requiring a `PopoverTrigger`, and
    `anchored_overlay_script` contains virtual rect handling, live update
    receive loop, and the `removedNodes` / `attributes` observer guard.
  - `Tree`: SSR `Tree { toggle_on_select: false, ... }` renders
    `data-dxui-tree-chevron` on branch rows; unit/interaction test verifies
    chevron click toggles expansion without changing selection and row click
    selects without toggling when `toggle_on_select: false` (while `true`
    preserves prior behavior).
  - `ResizableHandle`: SSR and script tests verify `on_resize_commit` prop,
    `["change", ...]` / `["commit", ...]` messages, keyboard commit invocation,
    and `removedNodes` observer guard.
  - `dxui` CLI: `init_command` in a source-copy fixture with no
    `dioxus-shadcn` dependency and no network / no `src/main.rs` succeeds and
    initializes `assets/dioxus-shadcn.css` and `src/components/ui/mod.rs`;
    crate-mode manifest detection remains strict.
  - `class_merge`: verify identical tokens emit no replacement report,
    distinct overrides log at `trace`, and unclassified tokens log at `debug`.
- `template_parity`, `cargo test --workspace --all-features`,
  `cargo clippy --workspace --all-targets --all-features -- -D warnings`,
  `npm run verify:docs`, `npm run verify:rfcs`,
  `npm run verify:tailwind-conflicts`, `scripts/generated-fixture-smoke.sh`,
  and `npm run verify:semver` pass.
