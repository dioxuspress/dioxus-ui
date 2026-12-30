# Textarea

Textarea is a styled multi-line text field with invalid and density-aware class
support.

## Source Copy

```bash
dxui add textarea
```

## Crate Feature

```toml
dioxus-shadcn = { version = "0.11", default-features = false, features = ["textarea"] }
```

## API Surface

- `Textarea`
- `TextareaSize` (`Sm`, `Md`, `Lg`)
- `TextareaVariant` (`Default`, `Ghost`, `Soft`)
- `textarea_class`
- `textarea_styled_class`

## Change Events

```rust
let mut notes = use_signal(String::new);

rsx! {
  Label { r#for: "notes", "Notes" }
  Textarea {
    id: "notes",
    value: notes(),
    on_value_change: move |value| notes.set(value),
  }
}
```

`Textarea` is controlled. Each `input` event calls `on_value_change` with the new
text, and the app passes it back as `value`. Other attributes, such as
`id`, `name`, `rows`, and `aria-describedby`, are passed to the textarea.

The counter and feedback examples use `chars().count()`. Each Unicode
scalar value counts once, including combining marks. The feedback form
trims both ends before checking the minimum of 12 and displaying a
local receipt. It never sends your text over the network.

## Raised fields

With the development components and stylesheet, put
`data-dxui-surface="raised"` on a wrapper.
Textarea uses the same corner radius, border and focus colors as Input.
Invalid fields retain destructive colors. Across all finishes and densities,
Sm, Md and Lg keep their 64, 96 and 128 px minimum heights. Touch previously
replaced these with 44 px. Use `class: "min-h-11"` to request that minimum.

## Accessibility Notes

Pair textareas with `Label` and set `invalid` when the field is invalid; it
renders `aria-invalid` and the destructive border.

Keyboard focus uses the theme ring. In forced colors, `Textarea`
shows a system outline. Include an error message with invalid fields so
users can identify errors even when the border color changes.
