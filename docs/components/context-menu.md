# Context Menu

Context Menu provides controlled menu parts for application commands. It reuses
dropdown primitive defaults and adds checkbox, radio, and shortcut parts.

## Source Copy

```bash
dxui add context-menu
```

## Crate Feature

```toml
dioxus-shadcn = { version = "0.11", default-features = false, features = ["context-menu"] }
```

## API Surface

- `ContextMenu`
- `ContextMenuTrigger`
- `ContextMenuContent`
- `ContextMenuGroup`
- `ContextMenuLabel`
- `ContextMenuItem`
- `ContextMenuCheckboxItem`
- `ContextMenuRadioGroup`
- `ContextMenuRadioItem`
- `ContextMenuSeparator`
- `ContextMenuShortcut`
- `ContextMenuSub`, `ContextMenuSubTrigger`, `ContextMenuSubContent`
- `ContextMenuPrimitiveConfig`
- `ContextMenuDismissBehavior`, `ContextMenuSide`, `ContextMenuAlign`
- `context_menu_content_class`
- `context_menu_item_class`
- `context_menu_checkbox_item_class`
- `context_menu_radio_item_class`
- `context_menu_sub_trigger_class`

The module also re-exports `DropdownPrimitiveConfig` for users importing from
`dioxus_shadcn::context_menu`.

## Behavior

Right-click the file or landscape, or use its menu button with a
tap, Enter or Space. With focus on the file button, press S to
toggle its star. Duplicate creates a single local copy. Delete copy
leaves the original intact. On the canvas, open Light and choose
Dusk, then select a zoom level. Switching languages keeps the changes.
Neither preview accesses your files.

The examples use `open` and `anchor_point` to place the menu next
to the button. Set `side_offset` to half the button height plus
a 12 px gap. Clear the explicit point in `on_open_change` so the next
right-click or Shift+F10 uses its own coordinates. While expanded,
the button passes pointer presses through to the trigger area so
a second press dismisses the menu.

With the development version, right-click the file again while
its menu is open. The panel moves to the new point without
closing, even inside a focusable tab panel. Live point updates
include the current `side_offset`. Update `anchored_overlay.rs`
alongside `context_menu.rs` when refreshing source copies.

With the development version, a positive `side_offset` on a
top or bottom menu also limits its height to the larger space
above or below the point. This keeps the example button reachable
at double text. The height limit leaves at least 4 rem for menu
content when the viewport allows it. On very short screens the
gap can shrink. A zero offset restores the full viewport limit.
Submenus measure their own space. Update `listbox.rs` too so
Home and End reveal the focused item, then rebuild Tailwind.
See [RFC 0202](../rfcs/0202-context-menu-button-clearance.md).

In the development version, menus and submenus reserve 8 px on each
side of the viewport. Long labels wrap and taller lists scroll to
reveal the focused item, including after Home or End. Custom size or
overflow classes can change that behavior. In RTL, marks use the
inline start and shortcut hints use the inline end. Review overrides
of `pl-8` and `ml-auto` when updating source copies.

`ContextMenu` owns whether the menu is open and its parts read it, so they
must sit inside it (see
[RFC 0077](../rfcs/0077-component-owned-state.md)). `ContextMenuTrigger` is
the area that opens it: a right click inside opens the menu at the pointer,
and Shift+F10 or the ContextMenu key on a focused element inside opens it at
that element.
Pass `open` and `on_open_change` to control it, or `default_open` to start it
open. A `ContextMenuRadioGroup` owns its value with `value`,
`default_value`, and `on_value_change`, and its items take a `value`; a
checkbox item keeps `checked`, which the app flips in its `onclick`. Checked
checkbox items show a check mark and checked radio items a dot in their
inset:

```rust
rsx! {
  ContextMenu {
    ContextMenuTrigger {
      textarea { "aria-label": "Notes", placeholder: "Write a note" }
    }
    ContextMenuContent {
      ContextMenuItem { onclick: move |_| copy_note(), "Copy note" }
    }
  }
}
```

- The menu is placed with its top-left corner at the pointer (`side`
  `Bottom`, `align` `Start`, `side_offset` `0`), flipping and shifting to stay
  8 pixels inside the viewport. Pass `anchor_point: Some((x, y))` on
  `ContextMenuContent` to position and live-reposition a controlled context
  menu from explicit viewport coordinates when mounted outside an
  `overflow-hidden` or CSS-transformed canvas container (see
  [RFC 0085](../rfcs/0085-canvas-workbench-overlay-and-input-ergonomics.md)).
  Shift+F10 dispatches a `contextmenu` event at the center of the focused
  element. In the development version the shortcut ignores IME composition,
  including key code 229. The ContextMenu key uses the browser event.
  The trigger has no Tab stop by default. Give it a focusable child.
- Opening focuses the first enabled item. ArrowDown and ArrowUp move focus and
  wrap at the ends, skipping disabled items; Home and End jump to the first and
  last item; typing a prefix focuses the next matching item.
- Enter, Space, or a click on an enabled item, including checkbox and radio
  items, calls the item's `onclick` and then closes the menu. Disabled items do
  not call `onclick`.
- Escape, a pointer press outside, and focus moving outside close it per
  `dismiss` (default `DismissBehavior::popover_default()`). Closing returns
  focus to the element focused before opening, unless focus already moved to
  another control.

Only the Web renderer is covered by `npm run verify:runtime-interactions`.


### Submenus

`ContextMenuSub` holds a nested menu
([RFC 0067](../rfcs/0067-menu-submenus.md)) and owns whether it is open; pass
`open` and `on_open_change` to control it:

```rust
rsx! {
  ContextMenuSub {
    ContextMenuSubTrigger { "Share" }
    ContextMenuSubContent {
      ContextMenuItem { onclick: move |_| copy_link(), "Copy link" }
    }
  }
}
```

- ArrowRight (ArrowLeft in right-to-left), Enter, Space, or a click on the
  trigger opens the submenu and focuses its first item; hovering the trigger
  opens it without moving focus.
- ArrowLeft (ArrowRight in right-to-left) or Escape inside the submenu closes
  that level and returns focus to the trigger.
- Choosing an item inside closes every level. Highlighting another item of
  the outer menu, or closing the outer menu, closes the submenu.
- The submenu opens at the trigger's inline end and flips when there is no
  room. Moving the pointer diagonally across sibling items closes it; there
  is no pointer grace area.

## Raised panels

With the development components and stylesheet, set
`data-dxui-surface="raised"` on a wrapper for a stronger edge and shadow.
`ContextMenuContent` uses the control radius.

## Accessibility Notes

Content uses `role="menu"`. Items use `menuitem`, `menuitemcheckbox`, or
`menuitemradio` roles, and the menu moves DOM focus between them. Sub
triggers use `aria-haspopup="menu"`, `aria-expanded`, and `aria-controls`,
and each submenu sits in a `group` and takes its name from its trigger.
