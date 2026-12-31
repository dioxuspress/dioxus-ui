# Color Picker

Color Picker pairs a native color swatch input with a validated `#RRGGBB` hex
field and optional preset swatches, separating live `on_value_change` previews
from discrete `on_value_commit` updates.

## Source Copy

```bash
dxui add color-picker
```

## Crate Feature

```toml
dioxus-shadcn = { version = "0.12", default-features = false, features = ["color-picker"] }
```

## API Surface

- `ColorPicker`
- `ColorPickerSize`
- `ColorSwatch`
- `ColorSwatchOption`
- `normalize_hex_color`
- `color_picker_class`
- `color_swatch_class`

```rust
let mut color = use_signal(|| "#2563EB".to_string());
let swatches = vec![
  ColorSwatchOption::new("Blue", "#2563EB"),
  ColorSwatchOption::new("Green", "#059669"),
  ColorSwatchOption::new("Purple", "#7C3AED"),
];

rsx! {
  ColorPicker {
    "aria-label": "Stroke color",
    size: ColorPickerSize::Sm,
    value: color(),
    swatches,
    on_value_change: move |next| color.set(next),
    on_value_commit: move |next| color.set(next),
  }
}
```

`size` selects `ColorPickerSize::Sm` (32px, aligned with `InputSize::Sm` and
`NumberInputSize::Sm`) or `ColorPickerSize::Md` (40px, default). Typing keeps
incomplete drafts such as `"#25"` intact while marking invalid non-empty values
with `aria-invalid="true"`. Valid hex edits and native color-dialog drags emit
`on_value_change`, while preset swatch clicks, native picker `change`, `Enter`,
and `blur` normalize `#RGB`/`#RRGGBB` to uppercase `#RRGGBB` and emit
`on_value_commit`. Set `allow_empty: true` when clearing to `""` means
inheriting a default theme color. Other attributes forward to the hex text
input.

When the parent echoes a live preview, the text and caret stay in place.
For example, typing `#abc` previews `#AABBCC` and you can continue to
`#abcdef`. Enter normalizes it to `#ABCDEF`. A subsequent blur without a
new edit no longer commits again. A different parent value replaces the
draft. Invalid non-empty text stays editable, and clearing without
`allow_empty` restores the parent value on blur.

## Accessibility Notes

Tab from Blue to Green in the example. A circle around the blue dot
marks the selection. The outer ring follows keyboard focus to Green.
Press Space to select it. In forced colors, the dots and the preview
and applied samples keep their colors. The controls use system colors.
Give a standalone `ColorSwatch` an `aria-label` if you omit its caption.

The default focus ring uses `--dxui-focus` or falls back to `--foreground`.
Invalid fields keep the error color. The row and swatches respect reduced
motion and `data-dxui-motion="off"`. These changes and the square Touch
target for rounded swatches follow 0.11.0.

With `UiDensity::Touch`, the field row is at least 48 px high. Both the
native trigger and the hex input have a 44 px minimum target, including
the small size. The trigger stays square as text grows. Row padding
and the gap shrink in narrow columns. Enter during composition stays
with the input method. Refresh `color_picker.rs` and `density.rs`
in source copies and rebuild Tailwind.

The native `<input type="color">` carries `aria-label` via `picker_label`
(`"Pick color"` by default), and extra attributes such as `aria-label` or `id`
forward to the `#RRGGBB` text input so both controls have distinct accessible
names. Preset swatches render as `<button type="button">` elements inside a
`role="group"` container with `aria-pressed="true|false"` and decorative color
dots (`aria-hidden="true"`). Set `lang: "zh"` on ColorPicker to change the
group name from "Preset colors" to "预设颜色". Supply translated swatch
names and `picker_label` separately. All interactive controls honor Touch Density
([RFC 0078](../rfcs/0078-touch-density.md)) and run without `'unsafe-eval'`
([RFC 0086](../rfcs/0086-color-picker-and-toolbar-workbench-primitives.md)).
