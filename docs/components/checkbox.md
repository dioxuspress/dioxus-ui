# Checkbox

Checkbox provides a controlled boolean input with styled checked and unchecked
states.

## Source Copy

```bash
dxui add checkbox
```

## Crate Feature

```toml
dioxus-shadcn = { version = "0.11", default-features = false, features = ["checkbox"] }
```

## API Surface

- `Checkbox`
- `CheckboxSize` (`Sm`, `Md`, `Lg`)
- `checkbox_class`
- `checkbox_sized_class`

## Change Events

```rust
let mut terms = use_signal(|| false);

rsx! {
  Checkbox {
    id: "terms",
    name: "terms",
    checked: terms(),
    on_checked_change: move |checked| terms.set(checked),
  }
  Label { r#for: "terms", "Accept terms" }
}
```

`Checkbox` is controlled. A click, Space, or a click on its `Label` calls
`on_checked_change` with the requested state, `!checked`, and the app passes
it back as `checked`. A disabled checkbox does not call it.

Other attributes, such as `id`, `name`, `value`, and `aria-describedby`, are
passed to the input.

## Indeterminate State

```rust
let mut items = use_signal(|| [true, false]);
let all = items().iter().all(|item| *item);
let some = items().iter().any(|item| *item);

rsx! {
  Checkbox {
    "aria-label": "Select all",
    checked: all,
    indeterminate: some && !all,
    on_checked_change: move |checked| items.set([checked, checked]),
  }
}
```

`indeterminate` sets the input's native `indeterminate` property, which
browsers announce as a mixed checkbox, and renders
`data-state="indeterminate"`. A change while mixed requests `true`. A click
clears the property in the browser; when the app keeps the checkbox mixed,
the component sets it again after the next render. The property is set in the
browser, so server-rendered HTML exposes the checkbox as unchecked until it
hydrates (see [RFC 0041](../rfcs/0041-checkbox-indeterminate-state.md)).

The input draws its own box with `appearance-none`: the checked state shows a
tick and the mixed state a dash, both on the primary fill. The marks are keyed
off `data-state`, so server-rendered HTML already shows them (see
[RFC 0045](../rfcs/0045-drawn-checkbox.md)). Each mark is a `::before` masked
to its shape and filled with `--primary-foreground`, so it follows the dark
theme and every theme preset ([RFC 0057](../rfcs/0057-theme-presets.md)).

## Accessibility Notes

In forced colors the next release draws the tick and dash with the
system `ButtonText` color and outlines the box with keyboard focus.
Colors change immediately when switching contrast palettes.
Tab to Select all and press Space to change the dash to a tick.
Uncheck one item to bring back the dash. For source copies, refresh
`checkbox.rs` and rebuild Tailwind.

Touch centers a 44 px target on each box. Leave at least 44 px between
centers, including wrapped rows. The example combines `min-h-8` on each
centered row with `gap-4` and `py-1.5 ps-4` on its parent under Touch.
That leaves 4 px between the targets so a tap near Select all stays
clear of the indented items. Padding keeps the first and last targets
inside a standalone page. Keep labels linked to stable IDs when changing
the display language.

The add-on cards use the title as the label and include both the price
and the description in `aria-describedby`. At narrow widths, the
description spans the card so it can use the space below the checkbox.

Pair checkboxes with a visible label or accessible name. Keep checked state in
application state so form and keyboard behavior remain predictable.

`Checkbox` changes color immediately when the system requests reduced
motion or an ancestor sets `data-dxui-motion="off"`.
