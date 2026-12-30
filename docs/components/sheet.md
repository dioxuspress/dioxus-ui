# Sheet

Sheet provides a modal side panel for settings, secondary forms, and contextual
workflows. It reuses dialog primitive configuration defaults and adds side-based
content classes.

## Source Copy

```bash
dxui add sheet
```

## Crate Feature

```toml
dioxus-shadcn = { version = "0.11", default-features = false, features = ["sheet"] }
```

## API Surface

- `Sheet`
- `SheetTrigger`
- `SheetOverlay`
- `SheetContent`
- `SheetHeader`
- `SheetFooter`
- `SheetTitle`
- `SheetDescription`
- `SheetClose`
- `SheetSide`
- `SheetSize`
- `SheetPrimitiveConfig`
- `SheetDismissBehavior`, `SheetFocusReturn`, `SheetFocusStrategy`,
  `SheetPortalTarget`
- `sheet_overlay_class`
- `sheet_content_class`
- `sheet_content_sized_class`

The module also re-exports `DialogPrimitiveConfig`, `DismissBehavior`,
`FocusReturn`, `FocusStrategy`, and `PortalTarget` for users importing from
`dioxus_shadcn::sheet`.

## Behavior

Pass `open` and `on_open_change` to `Sheet` for controlled state.
Use `default_open` for an initial value. The parts read that state from the root.

In the development version, put `SheetTitle` first and `SheetClose`
last inside `SheetContent`. They share the top row. A description
after the title spans the panel. Keep Close last to focus the first
field on entry. Give an icon-only button a text label with `sr-only`.

For an inline action, put `SheetClose` inside `SheetFooter` or your
own header. An explicit flex layout also places Close in document
order. Tall panels scroll internally on all four sides.

While open, the sheet locks page scroll and pads the root element for the
hidden scrollbar; nested modals share the lock, and the last to close
restores scrolling (see [RFC 0068](../rfcs/0068-modal-scroll-lock.md)).

- Escape on the content requests close when `dismiss.escape_key` is set.
- A click on the overlay requests close when `dismiss.outside_pointer` is set.
  The default `DismissBehavior::dialog_default()` leaves it off.
- `SheetClose` requests close unless `disabled`.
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
`SheetContent` keeps square corners against the screen edge.

In the development version the panel and backdrop fade in over 200 ms
and out over 135 ms. Focus and scroll release immediately on close.
The fading panel ignores clicks. System reduced motion or an ancestor
with `data-dxui-motion="off"` disables the effect. Keep the current
`side` when closing so the sheet stays on its edge during the fade.

## Accessibility Notes

Content uses `role="dialog"` and `aria-modal="true"`. Content
exposes `data-side` and `data-state` hooks. The app owns portal mounting.

`SheetContent` takes its name from a `SheetTitle` inside it and its description from a
`SheetDescription`: the parts get generated ids, and the content points
`aria-labelledby` and `aria-describedby` at the ones that are mounted. A
passed `aria-label`, `aria-labelledby`, or `aria-describedby` on `SheetContent`
replaces the generated value, so give a title-less one an `aria-label` (see
[RFC 0039](../rfcs/0039-dialog-names.md)).
