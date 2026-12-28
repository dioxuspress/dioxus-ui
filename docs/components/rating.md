# Rating

Rating lets the user pick a score from one to five stars, or to another
maximum.

## Source Copy

```bash
dxui add rating
```

## Crate Feature

```toml
dioxus-shadcn = { version = "0.11", default-features = false, features = ["rating"] }
```

## API Surface

- `Rating`
- `RatingSize` (`Sm`, `Md`, `Lg`)
- `rating_class`
- `rating_star_class`

```rust
let mut rating = use_signal(|| 0_u8);

rsx! {
  Rating {
    "aria-label": "Product rating",
    value: rating(),
    on_value_change: move |value| rating.set(value),
  }
  Rating { value: 4, size: RatingSize::Sm, read_only: true }
}
```

`value` runs from 0 (no rating) to `max` (default 5); the stars up to it are
filled with the warning color. A change calls `on_value_change` with the
chosen star. `size` selects `Sm`, `Md` (default), or `Lg`. Set
`read_only: true` to display a full-contrast static score (`role="img"`)
without radio inputs. `name` sets the radio group's form name; without it each
Rating gets a unique one. `disabled` disables every star.

## Accessibility Notes

Rating is a `role="radiogroup"` of native radio inputs, so Tab reaches it,
the arrow keys move between stars, and the value submits with a form. Each
star is named "{n} of {max}"; name the group with `aria-label` or
`aria-labelledby`. The focused star shows a ring around it (see
[RFC 0060](../rfcs/0060-input-components.md)).

On the development branch, set `lang: "zh"` on Rating for score names
such as “4 分，共 5 分”. This also sets the default read-only name.
An explicit `aria-label` or `aria-labelledby` still names the image.
The component reads its own `lang` during rendering, including SSR.

Stars wrap when space runs out. Touch reserves a separate target
for each star. To keep a single row, use `class: "flex-nowrap"`
where the full row fits. Refresh `rating.rs` in source copies and
rebuild Tailwind. Published 0.11.0 uses English star names. For
that version, apply `flex-wrap` and add
`[&_label]:after:hidden [&_input]:min-h-11 [&_input]:min-w-11 [&_input]:[mask-size:1.5rem]`
in Touch for medium stars. Use `1rem` for small stars and `2rem` for large ones.
