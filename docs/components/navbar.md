# Navbar

Navbar provides a top-level horizontal navigation bar with `NavbarStart`, `NavbarCenter`, and `NavbarEnd` slots.

## Source Copy

```bash
dxui add navbar
```

## Crate Feature

```toml
dioxus-shadcn = { version = "0.12", default-features = false, features = ["navbar"] }
```

## API Surface

- `Navbar`
- `NavbarStart`
- `NavbarCenter`
- `NavbarEnd`
- `navbar_class`
- `navbar_start_class`
- `navbar_center_class`
- `navbar_end_class`

```rust
rsx! {
  Navbar {
    NavbarStart { span { class: "font-semibold", "DioxusPress" } }
    NavbarCenter {
      nav { "aria-label": "Guides", class: "flex max-w-full flex-wrap gap-3",
        a { href: "/docs/getting-started", "Install" }
        a { href: "/docs/theming", "Themes" }
      }
    }
    NavbarEnd { a { href: "/blocks", "Blocks" } }
  }
}
```

## Narrow containers

In the current source, slots wrap in source order and the center
stays centered when both ends fit in equal space. Nested groups
such as the `nav` above need their own wrapping. Use `min-w-0`
on flexible inputs. Apply `flex-nowrap` only to a row or slot
that can fit all its contents.

With 0.11.0, add `flex-wrap py-2 wrap-break-word` to `Navbar` and
`max-w-full flex-wrap` to each slot. See the live examples
for fields and actions. Refresh `navbar.rs` and rebuild Tailwind
to get the latest defaults in an existing copy.

## Accessibility Notes

`Navbar` renders a `<header>`. Group primary links in a `nav` and
give different navigation regions distinct accessible names.
