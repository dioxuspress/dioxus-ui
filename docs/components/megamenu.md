# Megamenu

Megamenu renders a toggleable multi-column navigation panel with keyboard Escape dismissal and safe URL filtering.

## Source Copy

```bash
dxui add megamenu
```

## Crate Feature

```toml
dioxus-shadcn = { version = "0.12", default-features = false, features = ["megamenu"] }
```

## API Surface

- `Megamenu`
- `MegamenuTrigger`
- `MegamenuContent`
- `MegamenuColumn`
- `MegamenuHeading`
- `MegamenuLink`
- `megamenu_class`
- `megamenu_trigger_class`
- `megamenu_content_class`
- `megamenu_column_class`
- `megamenu_heading_class`
- `megamenu_link_class`

```rust
rsx! {
  Megamenu { class: "max-w-sm",
    MegamenuTrigger { "Components" }
    MegamenuContent {
      MegamenuColumn {
        MegamenuHeading { "Layout" }
        MegamenuLink { href: "/components/navbar".to_string(), "Navbar" }
        MegamenuLink { href: "/components/hero".to_string(), "Hero" }
      }
    }
  }
}
```

## Accessibility Notes

Use one button and one panel per root. Enter or Space toggles the
button's `aria-expanded` state. Tab and Shift+Tab move through ordinary
links. `MegamenuLink` filters unsafe schemes with `safe_href`.

In the current source, Escape closes the panel and returns focus to
the button. While open, `aria-controls` points at the panel. To change
its ID, pass matching `aria-controls` and `id` attributes. Version
0.11.0 uses `aria-haspopup` and closes without restoring focus.

## Layout

The current root fills up to 36 rem. In a toolbar give it the space
available for the open panel. Columns wrap as the root narrows. To
keep following content below the open links, set
`class: "relative top-auto"` on `MegamenuContent`. Refresh copied
modules with the matching CLI and rebuild Tailwind.
