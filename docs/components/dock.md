# Dock

Dock is a bottom navigation bar for phone layouts, with an icon and a label
per destination.

## Source Copy

```bash
dxui add dock
```

## Crate Feature

```toml
dioxus-shadcn = { version = "0.12", default-features = false, features = ["dock"] }
```

## API Surface

- `Dock`
- `DockItem`
- `DockLabel`
- `dock_class`
- `dock_item_class`
- `dock_label_class`

```rust
rsx! {
  Dock { "aria-label": "Main",
    DockItem { href: "/", active: true, HomeIcon {}, DockLabel { "Home" } }
    DockItem { href: "/search", SearchIcon {}, DockLabel { "Search" } }
    DockItem { href: "/profile", UserIcon {}, DockLabel { "Profile" } }
  }
}
```

The Dock is fixed to the bottom of the viewport. Reserve
`calc(4rem + env(safe-area-inset-bottom))` below the page content.
The current source adds the safe area to the height so the home
indicator leaves room for the icons. On 0.11.0, pass
`class: "h-[calc(4rem_+_env(safe-area-inset-bottom))]"` on `Dock`
to get the same height. Use `fixed: false` to keep it in the flow.

`DockItem` renders a link with `href` and a button without it.
`active` marks the current page with a short bar above the icon.
Tab moves the inset focus outline and leaves the current page
unchanged. With the router, apply `dock_item_class(active, "")` to a
`Link` and set `aria-current="page"` on the current link.

For an in-flow Dock in a narrow panel, put `@container` on the
panel. The phone example gives the Dock `grid h-auto grid-cols-2
@[12em]:grid-cols-4` and each item `min-h-16`. The four labels
then share one row when at least 12 em are available and two
rows at larger text sizes. Choose the breakpoint with your
longest translation visible.

## Accessibility Notes

Dock is a `nav` landmark; name it with `aria-label`. The active item sets
`aria-current="page"`, and each item's `DockLabel` gives it a visible name, so
keep the labels even when the icons are familiar (see
[RFC 0061](../rfcs/0061-mobile-navigation.md)).
