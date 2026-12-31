# Footer

Footer provides a semantic `<footer>` layout with `FooterLayout::Columns` and `FooterLayout::Centered` modes, `FooterNav` columns, and `FooterTitle` headings.

## Source Copy

```bash
dxui add footer
```

## Crate Feature

```toml
dioxus-shadcn = { version = "0.11", default-features = false, features = ["footer"] }
```

## API Surface

- `Footer`
- `FooterLayout` (`Columns`, `Centered`)
- `FooterNav`
- `FooterTitle`
- `footer_class`
- `footer_nav_class`
- `footer_title_class`

```rust
rsx! {
  Footer {
    FooterNav {
      FooterTitle { "Product" }
      a { href: "/blocks", "Blocks" }
      a { href: "/docs/theming", "Themes" }
    }
    FooterNav {
      FooterTitle { "Resources" }
      a { href: "/docs/getting-started", "Install" }
    }
  }
}
```

## Narrow containers

In the current source, `Columns` fits as many 11 rem columns
as the footer can hold. A narrower container gets one column
that fits its width. Use `grid-cols-2` for a fixed pair or
`FooterLayout::Centered` for a centered stack.

With 0.11.0, add `grid-cols-[repeat(auto-fit,minmax(min(100%,11rem),1fr))] md:grid-flow-row`
to the columns layout. The live examples also use
`px-[min(6%,2rem)] wrap-anywhere` in both layouts. Refresh
`footer.rs` and rebuild Tailwind to pick up the defaults in a copy.

## Accessibility Notes

`Footer` uses a semantic `<footer>` element, while `FooterNav` and `FooterTitle` use non-landmark containers so multiple footer columns never clash with page heading hierarchy or `<nav>` landmark uniqueness.
