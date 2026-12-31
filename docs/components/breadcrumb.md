# Breadcrumb

Breadcrumb provides semantic navigation composition parts. It owns structure and
styling only; routing, links, icons, and current-page decisions remain app-owned.

## Source Copy

```bash
dxui add breadcrumb
```

This generates:

```text
src/components/ui/breadcrumb.rs
```

## Crate Feature

```toml
dioxus-shadcn = { version = "0.11", default-features = false, features = ["breadcrumb"] }
```

## API Surface

- `Breadcrumb`
- `BreadcrumbList`
- `BreadcrumbItem`
- `BreadcrumbLink`
- `BreadcrumbPage`
- `BreadcrumbSeparator`
- `BreadcrumbEllipsis`
- class helpers for every part

## Accessibility Notes

- `Breadcrumb` renders a navigation region with a default `aria-label="breadcrumb"` that can be overridden via attributes when multiple breadcrumbs appear on one page.
- `BreadcrumbList` renders an ordered list.
- The development version lets `BreadcrumbItem` break long words to
  fit. Pass `class: "wrap-normal"` to keep normal line breaking. With
  0.11.0, pass `class: "wrap-anywhere"` to opt into breaking long words.
- `BreadcrumbSeparator` renders a decorative list item between two
  items. To keep a mark with the next label across line breaks, put
  an `aria-hidden` span before that label inside its `BreadcrumbItem`.
- `BreadcrumbLink { current: true }` and `BreadcrumbPage` expose
  `aria-current="page"`.
- `BreadcrumbLink` passes through anchor attributes such as `title` and
  `target`.
- In the development version, links show a 2 px outline as soon as
  they receive keyboard focus. Set `--dxui-focus` to change the color.
  Hover transitions respect reduced motion and `data-dxui-motion="off"`.
  For source copies, refresh `breadcrumb.rs` and rebuild Tailwind.
- The examples use links at least 48 px wide and 44 px tall. Their
  `::after` covers the whole link, including the rounded corners,
  without changing how the trail wraps.
- Routing and hidden labels for custom icons remain app-owned.
- The examples use absolute links to the component site and GitHub.
  Replace those URLs with your app's parent routes. Give each trail a
  distinct name and mark only one item as the current page.
