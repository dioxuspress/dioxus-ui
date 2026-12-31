# Drawer

Drawer provides a mobile-oriented bottom modal for task flows. It is a separate
public component from Sheet because it has bottom-first sizing and mobile usage
guidance, but it reuses dialog primitive configuration defaults.

## Source Copy

```bash
dxui add drawer
```

## Crate Feature

```toml
dioxus-shadcn = { version = "0.11", default-features = false, features = ["drawer"] }
```

## API Surface

- `Drawer`
- `DrawerTrigger`
- `DrawerOverlay`
- `DrawerContent`
- `DrawerHeader`
- `DrawerFooter`
- `DrawerTitle`
- `DrawerDescription`
- `DrawerClose`
- `DrawerPrimitiveConfig`
- `drawer_overlay_class`
- `drawer_content_class`

The module also re-exports `DialogPrimitiveConfig` for users importing from
`dioxus_shadcn::drawer`.

## Behavior

Pass `open` and `on_open_change` to `Drawer` for controlled state.
Use `default_open` for an initial value. The parts read that state from the root.

In the development version, put `DrawerClose` in `DrawerFooter` for
an inline Cancel action. For a corner button, put `DrawerTitle` first
and `DrawerClose` last directly inside `DrawerContent`. They share
the top row and the description below gets the full width. Label
an icon-only button with `sr-only` text.

Tall panels scroll internally up to 85% of the dynamic viewport
height. In Touch density the default Close target measures at least
44 × 44 CSS pixels. When updating a source copy, include the `density`
module, refresh `drawer.rs` and rebuild Tailwind.

The examples also work with 0.11.0. Keep their scroll and focus
classes and `static opacity-100` on Cancel when using that release.

While open, the drawer locks page scroll and pads the root element for the
hidden scrollbar; nested modals share the lock, and the last to close
restores scrolling (see [RFC 0068](../rfcs/0068-modal-scroll-lock.md)).

- Escape on the content requests close when `dismiss.escape_key` is set.
- A click on the overlay requests close when `dismiss.outside_pointer` is set.
  The default `DismissBehavior::dialog_default()` leaves it off.
- `DrawerClose` requests close unless `disabled`.
- If focus has already moved inside during opening, keep it there.
  Otherwise focus the element marked `data-dxui-autofocus`, such as a
  keyboard-managed Calendar day, otherwise the first focusable element, or the
  content itself.
- Tab and Shift+Tab wrap inside the content while it is open, skipping
  `tabindex="-1"` elements.
- Closing, or removing the content from the tree, restores focus to the element
  that was focused before opening, unless focus had already moved to a control
  outside the content.

## Raised panels

With the development components and stylesheet, set
`data-dxui-surface="raised"` on a wrapper for a stronger edge and shadow.
`DrawerContent` rounds only the upper corners.

In the development version the panel and backdrop fade in over 200 ms
and out over 135 ms. Focus and scroll release immediately on close.
The fading panel ignores clicks. System reduced motion or an ancestor
with `data-dxui-motion="off"` disables the effect.

## Accessibility Notes

Content uses `role="dialog"` and `aria-modal="true"`. Portal mounting,
touch gestures, and drag-to-dismiss behavior are deferred.

`DrawerContent` takes its name from a `DrawerTitle` inside it and its description from a
`DrawerDescription`: the parts get generated ids, and the content points
`aria-labelledby` and `aria-describedby` at the ones that are mounted. A
passed `aria-label`, `aria-labelledby`, or `aria-describedby` on `DrawerContent`
replaces the generated value, so give a title-less one an `aria-label` (see
[RFC 0039](../rfcs/0039-dialog-names.md)).
