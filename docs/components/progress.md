# Progress

Progress displays completion for a bounded task.

## Source Copy

```bash
dxui add progress
```

## Crate Feature

```toml
dioxus-shadcn = { version = "0.12", default-features = false, features = ["progress"] }
```

## API Surface

- `Progress` (`value`, `max`, `variant`, `size`, `class`, `indicator_class`)
- `ProgressVariant` (`Default`, `Success`, `Warning`, `Destructive`, `Info`)
- `ProgressSize` (`Xs`, `Sm`, `Md`, `Lg`)
- `progress_class`
- `progress_sized_class`
- `progress_indicator_class`
- `progress_indicator_variant_class`

Use the task's own units. For three files out of five, pass `value: 3.0`
and `max: 5.0`. Supply the file count as `aria-valuetext` if it helps
readers interpret the percentage.

To match the upload example's timing to the buttons, set
`indicator_class: "duration-[var(--dxui-duration-fast,135ms)] ease-[var(--dxui-ease,ease-out)]"`.
The fill can reverse while moving. Update the count and accessible
value immediately, even if motion is off.

In the working tree, a zero, negative or nonfinite maximum renders
an empty bar with a maximum of 100. Values clamp to the range and NaN
counts as zero. The fill uses width from the inline start edge,
respects reduced motion and `data-dxui-motion="off"` and uses system
colors in forced colors mode. Refresh `progress.rs` and rebuild Tailwind
for source copies. On 0.11.0, validate the range before rendering.
That release translates the fill from the left in both directions.

## Accessibility Notes

Progress uses `role="progressbar"` with value attributes. Provide surrounding
text when users need to know what task is progressing.

ARIA requires a progress bar to have a name. `Progress` passes through
attributes such as `aria-label`, `aria-labelledby`, and `aria-valuetext`
(see [RFC 0038](../rfcs/0038-form-control-naming.md)).
