# Switch

Switch provides a controlled on/off control with styled track and thumb parts.

## Source Copy

```bash
dxui add switch
```

## Crate Feature

```toml
dioxus-shadcn = { version = "0.11", default-features = false, features = ["switch"] }
```

## API Surface

- `Switch`
- `SwitchSize` (`Sm`, `Md`, `Lg`)
- `switch_class`
- `switch_sized_class`
- `switch_thumb_class`
- `switch_thumb_sized_class`

## Change Events

```rust
let mut wifi = use_signal(|| false);

rsx! {
  Label { r#for: "wifi", "Wi-Fi" }
  Switch {
    id: "wifi",
    checked: wifi(),
    on_checked_change: move |checked| wifi.set(checked),
  }
}
```

`Switch` is controlled. A click, Space, Enter, or a click on its `Label`
calls `on_checked_change` with the requested state, `!checked`, and the app
passes it back as `checked`. A disabled switch does not call it.

Other attributes, such as `id`, `name`, `aria-label`, and
`aria-describedby`, are passed to the button. The button and its thumb render
`data-state="checked"` or `"unchecked"` for `data-[state=checked]:` variants.

## Accessibility Notes

The development version uses `muted-foreground` for the off track and
`primary-foreground` for the on thumb. Override `--dxui-track` and
`--dxui-thumb` on the switch. In forced colors the thumb uses
`ButtonText` and keyboard focus draws a separate outline. Refresh
`switch.rs` in existing copies and rebuild Tailwind.

In the development version, the thumb travels for 200 ms while
`aria-checked` changes immediately. Customize `--dxui-duration` and
`--dxui-ease` on the parent. An ancestor with `data-dxui-motion="off"`
or a system request for reduced motion snaps the thumb to its final edge.

The development version moves the checked thumb to the inline end in
both directions. At a 16 px root font size the three tracks measure
36 × 20, 44 × 24 and 52 × 28 CSS px in every density. Leave room around
the track for its centered 44 px Touch target. A 52 px column fits
all three sizes. Center each switch in a row at least 32 px tall
with a 12 px gap between rows. Give a disabled neighbor an extra
12 px of space. In WebKit a tap at its edge can otherwise activate
the enabled switch next to it.

Below 12 em of available width, the sizes example places the label
below each switch. Below 14 em the settings example puts the switch
between its label and description. The required security alert has
both the badge and the description in `aria-describedby`. Only the
other three switches count toward the total.

Use switch semantics for settings that take effect immediately. Use checkbox
semantics instead when the value is submitted as part of a form.

Give every switch an accessible name, either a `Label` whose `for` matches the
switch `id` or an `aria-label`. A switch is a button, so it is not submitted
with a native form; render a hidden input from the same state if you need one.
