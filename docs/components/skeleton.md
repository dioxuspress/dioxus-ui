# Skeleton

Skeleton provides an animated placeholder for loading UI.

## Source Copy

```bash
dxui add skeleton
```

## Crate Feature

```toml
dioxus-shadcn = { version = "0.13", default-features = false, features = ["skeleton"] }
```

## API Surface

- `Skeleton`
- `skeleton_class`

## Layout and motion

Use `class` to match the shape of the incoming content. Reserve space for
an avatar with `shrink-0` and give the text a flexible column. Inside
that column, use widths like `w-3/4` so lines fit narrow screens.
The feed and table examples need only `skeleton`. The profile also
uses `button` to switch between the two states without a network request.

On muted backgrounds, use `class: "bg-muted-foreground/20"` with
0.11.0. This is the default after 0.11.0. To keep the previous
color, use `class: "bg-accent"`. Refresh `skeleton.rs` and rebuild
Tailwind when updating source copies.

The pulse stops when the system requests reduced motion or an ancestor
has `data-dxui-motion="off"`. This behavior was added after 0.11.0.
On 0.11.0, keep the examples' `--animate-pulse` overrides on the
wrapper and rebuild Tailwind.

## Accessibility Notes

Each shape has `aria-hidden="true"`. Use one persistent `role="status"`
for the loading message. Keep it outside the region marked
`aria-busy="true"`, then clear the busy state when content arrives.
