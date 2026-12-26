# Input

Input is a styled single-line text field with an invalid state.

## Source Copy

```bash
dxui add input
```

## Crate Feature

```toml
dioxus-shadcn = { version = "0.11", default-features = false, features = ["input"] }
```

## API Surface

- `Input` (`value`, `placeholder`, `size`, `variant`, `disabled`, `invalid`, `class`, `on_value_change`)
- `InputSize` (`Sm`, `Md`, `Lg`)
- `InputVariant` (`Default`, `Ghost`, `Soft`)
- `input_class`
- `input_styled_class`

## Density

With the development stylesheet and `data-dxui-surface="raised"` on a
wrapper, `DensityProvider` set to `UiDensity::Compact` makes a medium
Input 32 px high. This includes an omitted size. Sm and Lg stay 32 and
48 px. The standalone class helpers do not read the provider.

## Change Events

```rust
let mut notes = use_signal(String::new);

rsx! {
  Label { r#for: "notes", "Notes" }
  Input {
    id: "notes",
    value: notes(),
    on_value_change: move |value| notes.set(value),
  }
}
```

`Input` is controlled. Each `input` event calls `on_value_change` with the new
text, and the app passes it back as `value`. Other attributes, such as
`id`, `name`, `type`, `autocomplete`, and `aria-describedby`, are passed to the input.

## Accessibility Notes

Pair inputs with `Label` and set `invalid` when the field is invalid; it renders
`aria-invalid` and the destructive border.

`Input` changes color immediately when the system requests reduced
motion or an ancestor sets `data-dxui-motion="off"`.
