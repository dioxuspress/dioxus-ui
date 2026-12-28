# Popover

Popover provides primitive overlay configuration with styled content, header,
title, and description parts.

## Source Copy

```bash
dxui add popover
```

## Crate Feature

```toml
dioxus-shadcn = { version = "0.11", default-features = false, features = ["popover"] }
```

## API Surface

- `Popover`
- `PopoverTrigger`
- `PopoverContent`
- `PopoverHeader`
- `PopoverTitle`
- `PopoverDescription`
- `PopoverPrimitiveConfig`
- `PopoverDismissBehavior`, `OverlaySide`, `OverlayAlign`
- `popover_content_class`

## Behavior

`Popover` owns whether the popover is open and its parts read it, so they
must sit inside it (see
[RFC 0077](../rfcs/0077-component-owned-state.md)). `PopoverTrigger` toggles
it and anchors the content; it renders an unstyled `button`, so style it with
`class`:

```rust
rsx! {
  Popover {
    PopoverTrigger {
      class: button_class(ButtonVariant::Outline, ButtonSize::Md, use_density(), ""),
      "Share"
    }
    PopoverContent { PopoverTitle { "Share link" } }
  }
}
```

Pass `open` and `on_open_change` to control it, or `default_open` to start it
open; `on_open_change` hears every change in both modes. The trigger sets
`aria-expanded` and points `aria-controls` at the content.

- Content is placed next to the trigger (or a virtual viewport rectangle via
  `anchor_rect: Option<(f64, f64, f64, f64)>`, `(left, top, width, height)`,
  for floating toolbars anchored to text selections without a trigger element)
  on `side` (default `Bottom`) with `align` (default `Center`) and `side_offset`
  (default `4`) pixels, using fixed positioning. It flips to the opposite side
  when the preferred side lacks room, shifts along the cross axis to stay 8
  pixels inside the viewport, follows window resize and scroll while open, and
  repositions live whenever `anchor_rect` changes while open.
- Escape, a pointer press outside the content and trigger, and focus moving
  outside close it per `dismiss` (default
  `DismissBehavior::popover_default()`). Presses on the trigger are inside, so it
  keeps toggling.
- Opening leaves focus in place. Tab into the panel to edit its fields.

## When to apply edits

The width example updates the column on each valid input. Enter 45,
then clear the field and press Escape. The column stays at 45%.

The filter example keeps a draft while the panel is open. Select
Paused and press Escape to discard the change. To see only paused
campaigns, choose Reset, check Paused and choose Apply. Applying
an empty selection shows all campaigns.

## Development version

With the current components and stylesheet, the panel wraps long words
and scrolls within the viewport. Placement follows changes to the size
of the open panel. Use `class` to override the width, maximum height or
overflow. You can set the trigger's `id`. If you also set an `id` on
`PopoverContent`, pass that value as `aria-controls` on the trigger.
Refresh `popover.rs`, `overlay_root.rs` and `anchored_overlay.rs` in
source copies and rebuild Tailwind.

Closing from inside returns focus to the trigger, including after Escape.
An outside press or focus moving to another control leaves focus there.
A virtual rectangle has no focus target. If you control `open`, focus
returns only when you close the panel.

The Web renderer is covered by `npm run verify:runtime-interactions` and the
Desktop renderer by `npm run verify:desktop-interactions`, and the iOS
Simulator by `npm run verify:mobile-interactions`, and an Android emulator by
`npm run verify:android-interactions`.

## Raised panels

With the development components and stylesheet, set
`data-dxui-surface="raised"` on a wrapper for a stronger edge and shadow.
`PopoverContent` uses the same corners and depth as Dialog.

## Accessibility Notes

Use popovers for supplemental interactive content. Configure dismissal behavior
carefully so keyboard and pointer users can close the surface predictably.

`PopoverContent` takes its name from a `PopoverTitle` inside it and its description from a
`PopoverDescription`: the parts get generated ids, and the content points
`aria-labelledby` and `aria-describedby` at the ones that are mounted. A
passed `aria-label`, `aria-labelledby`, or `aria-describedby` on `PopoverContent`
replaces the generated value, so give a title-less one an `aria-label` (see
[RFC 0039](../rfcs/0039-dialog-names.md)).
