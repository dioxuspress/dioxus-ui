# Progress

Progress displays completion for a bounded task.

## Source Copy

```bash
dxui add progress
```

## Crate Feature

```toml
dioxus-shadcn = { version = "0.11", default-features = false, features = ["progress"] }
```

## API Surface

- `Progress` (`value`, `max`, `variant`, `size`, `class`, `indicator_class`)
- `ProgressVariant` (`Default`, `Success`, `Warning`, `Destructive`, `Info`)
- `ProgressSize` (`Xs`, `Sm`, `Md`, `Lg`)
- `progress_class`
- `progress_sized_class`
- `progress_indicator_class`
- `progress_indicator_variant_class`

## Accessibility Notes

Progress uses `role="progressbar"` with value attributes. Provide surrounding
text when users need to know what task is progressing.

ARIA requires a progress bar to have a name. `Progress` passes through
attributes such as `aria-label`, `aria-labelledby`, and `aria-valuetext`
(see [RFC 0038](../rfcs/0038-form-control-naming.md)).
