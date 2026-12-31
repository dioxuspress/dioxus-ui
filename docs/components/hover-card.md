# Hover Card

Hover Card shows rich preview content for a link. It opens on
hover and keyboard focus, and reuses popover primitive placement and
dismissal defaults.

## Source Copy

```bash
dxui add hover-card
```

## Crate Feature

```toml
dioxus-shadcn = { version = "0.11", default-features = false, features = ["hover-card"] }
```

## API Surface

- `HoverCard`
- `HoverCardTrigger`
- `HoverCardContent`
- `HoverCardHeader`
- `HoverCardTitle`
- `HoverCardDescription`
- `HoverCardSide`
- `HoverCardAlign`
- `HoverCardPrimitiveConfig`
- `hover_card_content_class`

The module also re-exports `OverlaySide`, `OverlayAlign`, and
`PopoverPrimitiveConfig` for users importing from `dioxus_shadcn::hover_card`.

## Behavior

`HoverCard` owns whether the card is open and its parts read it, so they must
sit inside it (see [RFC 0077](../rfcs/0077-component-owned-state.md)):

```rust
rsx! {
  HoverCard {
    HoverCardTrigger { href: "/users/dioxus", "@dioxus" }
    HoverCardContent { "Fullstack app framework for Rust." }
  }
}
```

Pass `open` and `on_open_change` to control it, or `default_open` to start it
open; `on_open_change` hears every change in both modes.

- Hovering the trigger opens it after `open_delay_ms` (default `700`).
  Keyboard focus on the trigger opens it at once.
- Move from the trigger to the card within `close_delay_ms` (default
  `300`) to reach links inside it. With the development version, leaving
  both with the pointer keeps the card open while either has focus.
- A press on the trigger follows the link and keeps the card open.
- Touch pointers do not open the card.
- `HoverCardTrigger` renders an `a` with the required `href` and passes
  through anchor attributes such as `target` and `rel`.
- The content anchors to `HoverCardTrigger`.
- Content is placed next to its anchor using fixed positioning, flips to the
  opposite side when the preferred side lacks room, shifts to stay inside the
  viewport, and follows resize and scroll. `side_offset` defaults to `4`
  pixels.
- `side` defaults to `Bottom` and `align` to `Center`. The rendered
  `data-side` switches to the flipped side while placed.
- Escape, a pointer press outside, and focus moving outside close it per
  `dismiss` (default `DismissBehavior::popover_default()`).

The Web renderer is covered by `npm run verify:runtime-interactions`.

## Development version

The card keeps an 8 px viewport inset and wraps long words. Above or
below the link it scrolls within the larger available space. Placement
tracks panel size changes and works with a custom trigger `id`.

If the browser tabs into the scrolling card, a 2 px outline shows
where the arrow keys and End will scroll. The card adds no tab
stop of its own. To change the outline color, set `--dxui-focus`
or replace a custom `focus-visible:ring-primary` with
`focus-visible:outline-primary`. The trigger accepts your link styles.

Escape from a link inside the card returns focus to the trigger on
close. Composition and cancelled Escape events leave the card open.
Tab into the page to continue without returning to the trigger.
Moving focus to another control sends one close request. Set
`dismiss.focus_outside` to `false` to keep the card open on that
move. An outside press has its own `outside_pointer` option.

For source copies, refresh `hover_card.rs`, `hover_open.rs` and
`anchored_overlay.rs` together and rebuild Tailwind. Check any
custom `max-w-*`, `max-h-*`, `wrap-*` or `overflow-*` classes.

## Raised panels

With the development components and stylesheet, set
`data-dxui-surface="raised"` on a wrapper for a stronger edge and shadow.
`HoverCardContent` uses the same corners and depth as Dialog.

## Accessibility Notes

In the profile example, tap `@dioxus` to visit the project or
open **Project details** to read the same description in the page.
The native `details` element also works with a keyboard. Both
paths use one text value and only the `hover-card` feature.

The card is a preview for sighted pointer and keyboard users; the trigger has
no ARIA link to it, and the content renders no role, as in the Radix Hover
Card (see [RFC 0055](../rfcs/0055-open-state-accessibility-audit.md)). Mobile behavior should not rely on hover; use tap/click
disclosure or prefer Popover/Sheet for critical actions. Skipping the delay
between adjacent cards, touch opening, and triggers other than links are not
implemented (see
[RFC 0023](../rfcs/0023-hover-card-hover-and-focus-opening.md)).
