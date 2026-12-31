# Number Input

Number Input is a field for a number, such as a quantity, with buttons and
arrow keys that step it within optional bounds.

## Source Copy

```bash
dxui add number-input
```

## Crate Feature

```toml
dioxus-shadcn = { version = "0.12", default-features = false, features = ["number-input"] }
```

## API Surface

- `NumberInput`
- `NumberInputSize`
- `number_input_class`
- `number_input_sized_class`

```rust
let mut quantity = use_signal(|| 1.0);

rsx! {
  NumberInput {
    "aria-label": "Quantity",
    size: NumberInputSize::Sm,
    decrement_label: "Decrease quantity",
    increment_label: "Increase quantity",
    min: 1.0,
    max: 99.0,
    value: quantity(),
    on_value_change: move |value| quantity.set(value),
    on_value_commit: move |value| quantity.set(value),
  }
}
```

`value` and `step` (default 1) are `f64`. `min` and `max` are optional, and
`size` selects `NumberInputSize::Xs` (28px), `NumberInputSize::Sm` (32px), or
`NumberInputSize::Md` (40px, default). The input keeps the text being typed,
so "-" or "1." survive a render, and calls `on_value_change` with each complete
number. Button clicks, ArrowUp, ArrowDown, Home, End, Enter and blur clamp to
the bounds, round to the step's decimals (so 0.1 + 0.2 reads 0.3), and invoke
`on_value_commit`. The buttons disable at a bound. `decrement_label` and
`increment_label` name the buttons, "Decrease" and "Increase" by default.
Include the field name when a form has several steppers.
Other attributes, such as `id` and `name`, go to the input.

## Accessibility Notes

Try typing 9 in Quantity and clicking Increase quantity. At 10 the
button disables and focus stays in the input. Press ArrowDown to
return to 9 or Tab to move to Weight. Clicking a step button during
an edit commits once. Moving to a different field still commits on
blur. Using a button alone leaves the text input unfocused.

The row shows a focus outline in forced colors. In ordinary colors
the ring uses `--dxui-focus` with `--foreground` as a fallback.
Invalid fields keep the destructive ring. The row and buttons
respect reduced motion and `data-dxui-motion="off"`. These changes
and the 4 px default Touch radius limit follow 0.11.0.

With `UiDensity::Touch`, all sizes reserve at least 48 px for the row so
the border and rounded corners leave a 44 px target for each step button
and the text field. Step buttons use at most one quarter of the available
width each, subject to the Touch minimum. During composition the input
method handles the keys. Refresh `number_input.rs` and `density.rs` in
source copies and rebuild Tailwind.

The input is a text field with `role="spinbutton"`, `inputmode="decimal"`,
and `aria-valuenow`, `aria-valuemin`, and `aria-valuemax`. ArrowUp and
ArrowDown step, and Home and End go to the bounds. The buttons are
`tabindex="-1"`, since the keys do the same; they still have names for touch
screen readers. A native `type="number"` input is not used: it reports an
empty value while its text is incomplete (see
[RFC 0060](../rfcs/0060-input-components.md)).
