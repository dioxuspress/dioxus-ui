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

## Live email example

The Web demo combines `type="email"` with a `pattern` requiring a dotted
domain. It reads the input's `validity.valid` on each edit and updates
the hint and `aria-invalid` together. An empty field is allowed. A valid
format tells you nothing about delivery or ownership.

The example's Web manifest includes `web-sys` and `wasm-bindgen` for
the browser event. They are only direct dependencies of this recipe.
Without a browser event the demo leaves the edited field neutral.

## Accessibility Notes

Pair inputs with `Label` and set `invalid` when the field is invalid; it renders
`aria-invalid` and the destructive border.

`Input` changes color immediately when the system requests reduced
motion or an ancestor sets `data-dxui-motion="off"`.

In development builds, the 2 px focus ring uses `--foreground`.
To keep a custom theme ring, set `--dxui-focus: var(--ring)` on
the field. Invalid fields keep the destructive ring. Include a
text error message so users can identify the problem in forced
colors, where the system draws the outline.

Version 0.11.0 uses `--ring`. The first example includes local
styles for the stronger ring and the forced colors outline.
