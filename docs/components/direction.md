# Direction

Direction provides a small scoped wrapper for native left-to-right and
right-to-left text direction.

## Source Copy

```bash
dxui add direction
```

## Crate Feature

```toml
dioxus-shadcn = { version = "0.12", default-features = false, features = ["direction"] }
```

## API Surface

- `Direction`
- `TextDirection`
- `direction_class`

## Scope the reading direction

```rust
rsx! {
  Direction { dir: TextDirection::Rtl,
    section { class: "grid gap-2",
      p { lang: "ar", "رقم الحجز" }
      Direction { dir: TextDirection::Ltr,
        code { "DX-2407" }
      }
    }
  }
}
```

This example needs only `direction`. The Arabic label for “Booking
reference” starts on the right. The inner code `DX-2407` starts on
the left. Use `lang` to identify the language and `dir` to set the
reading direction. Both apply locally.

Omitting `dir` explicitly sets `TextDirection::Ltr`. To inherit the
parent's direction, render the children directly. The default
`display: contents` keeps the children in the surrounding layout.
Use `class: "block"` to give the wrapper its own box for borders
or padding.

## Accessibility Notes

`Direction` sets matching `dir` and `data-direction` attributes.
The interactive example also uses `tabs`. Focus tab 1. Press Left
in RTL or Right in LTR to select tab 2. Keep the items in source
order and preserve the selection when switching direction.

Tabs, Radio Group, Toggle Group, Menubar and Navigation Menu read
the computed direction for horizontal navigation. Home and End
still follow source order. Vertical keys keep their meaning
(see [RFC 0025](../rfcs/0025-right-to-left-arrow-mirroring.md)).
