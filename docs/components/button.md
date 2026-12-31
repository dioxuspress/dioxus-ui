# Button

Button is the primary command component for actions and form submission.

## Source Copy

```bash
dxui add button
```

## Crate Feature

```toml
dioxus-shadcn = { version = "0.11", default-features = false, features = ["button"] }
```

## API Surface

- `Button` (`variant`, `size`, `disabled`, `loading`, `class`, `onclick`)
- `ButtonVariant` (`Primary`, `Secondary`, `Destructive`, `Outline`, `Ghost`, `Link`, `Soft`, `Dash`)
- `ButtonSize` (`Xs`, `Sm`, `Md`, `Lg`, `Icon`, `IconSm`, `IconLg`)
- `button_class`
- `DensityProvider`, `use_density`, `UiDensity`

`ButtonVariant::Link` draws foreground-colored text with a primary underline
on hover. `ButtonVariant::Soft` and `ButtonVariant::Dash` use `text-foreground`
on a tinted fill or with a dashed border ([RFC 0057](../rfcs/0057-theme-presets.md)).
Setting `loading: true` disables the button, sets `aria-busy="true"`, and prepends an
inline spinner (`size-3` at `Xs` and `IconSm`, `size-4` otherwise).

In the development version, Primary, Secondary and Destructive stay
opaque on hover. Look for an inner edge on flat buttons and a deeper
shadow on raised buttons. Soft goes from 10% to 12% primary. Test
contrast again if you change `--dxui-fill`, `--dxui-tint` or `hover:bg-*`.
When updating a source copy, refresh `button.rs` and rebuild Tailwind.

On 0.11.0, pass `class: "hover:bg-primary hover:underline"` to Primary.
Use `hover:bg-secondary` or `hover:bg-destructive` with the same underline
for the other fills. For Soft use `class: "hover:bg-primary/12"`.

For a label that can wrap, try `class: "h-auto py-1.5 wrap-anywhere"`
on `Sm` or `class: "h-auto py-2.5 wrap-anywhere"` on `Md`. This keeps
the Touch minimum and lets text set the height. See the
[Empty actions](empty.md).

For a small outlined button, `h-auto py-[calc(0.375rem-1px)] wrap-anywhere`
allows for the 1 px border and keeps a short label at 32 px with
the default text size. The same classes work in the last argument
of `button_class` on a trigger. Check the [Drawer example](drawer.md)
and [button measurements](../rfcs/0150-button-label-reflow.md#button-height).

## Events

```rust
rsx! {
  Button { onclick: move |_| save(), "Save" }
  Button { r#type: "button", "aria-label": "Close", onclick: move |_| close(), "×" }
}
```

A click, Enter, or Space calls `onclick` with the mouse event. Other
attributes, such as `type`, `name`, and `aria-label`, are passed to the
button. Inside a form the button keeps the native `submit` type; pass
`r#type: "button"` for a button that should not submit.

## Density

In the development version, put `data-dxui-surface="raised"` on a wrapper
with the current token stylesheet to try the density changes. Compact
uses 32 px for Md and Icon. Touch uses a 48 px minimum in both dimensions
so even a small rounded icon button keeps a 44 px hit area. Xs stays 28 px
high outside Touch. Removing the attribute restores the original sizes.

`Button` takes its density from the nearest `DensityProvider`
([RFC 0078](../rfcs/0078-touch-density.md)), `Comfortable` without one. Under
`Touch` it is at least 48 CSS pixels high and 44 wide, a touch target; at
`Comfortable` the size alone sets the height (`Sm` is 32 pixels), and at
`Compact` `Xs` keeps its 28 pixel height ([RFC 0083](../rfcs/0083-desktop-workstation-ergonomics-and-fixes.md)):

```rust
rsx! {
  DensityProvider { density: UiDensity::Touch,
    Button { "Save" }
  }
}
```

An element styled as a button, such as an overlay trigger, passes the same
density to `button_class(variant, size, use_density(), "")`. Every
interactive component follows the provider the same way.

## Accessibility Notes

In the development version, keyboard focus draws a 2 px foreground
ring outside a 2 px background gap. Forced colors use an outline.
Set `--dxui-focus` and `--dxui-offset` to customize the ring color
and gap. Leave space around buttons so a parent cannot clip the ring.
For 0.11.0, add `focus-visible:ring-foreground focus-visible:ring-offset-2 focus-visible:ring-offset-background focus-visible:outline-hidden`
to `class` for the same treatment.

In the development version, a raised button changes depth over 135 ms.
Set `--dxui-duration-fast` and `--dxui-ease` to change the timing.
Set `data-dxui-motion="off"` on an ancestor to stop transitions and the
spinner. The system reduced motion setting does the same. Keep a label
such as “Saving” alongside the busy indicator.

Use `disabled` for unavailable actions. Icon-only buttons should provide an
accessible label, such as `aria-label`, through the consuming app.
