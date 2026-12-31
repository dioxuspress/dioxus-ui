# Hero

Hero renders a full-width showcase section with centered content and an optional `HeroOverlay` backdrop.

## Source Copy

```bash
dxui add hero
```

## Crate Feature

```toml
dioxus-shadcn = { version = "0.12", default-features = false, features = ["hero"] }
```

## API Surface

- `Hero`
- `HeroOverlay`
- `HeroContent`
- `hero_class`
- `hero_overlay_class`
- `hero_content_class`

```rust
rsx! {
  Hero { class: "@container grid-cols-1 wrap-anywhere",
    HeroOverlay {}
    HeroContent { class: "w-full min-w-0 p-[min(5%,2rem)]",
      div {
        h1 { class: "text-3xl font-bold", "Build Full-Stack Rust Apps" }
        p { class: "mt-2 text-muted-foreground", "Ship faster with Dioxus 0.7 components." }
      }
    }
  }
}
```

In a narrow column, `grid-cols-1` lets the overlay and content
share a track that can shrink. For a split layout, give
`HeroContent` the additional classes `grid grid-cols-1 @[36em]:grid-cols-2`.
The second column appears when the Hero itself has room for it,
even inside a wide desktop page.

## Accessibility Notes

`Hero` renders a `<section>` container and marks `HeroOverlay` with `aria-hidden="true"` so decorative backdrops are ignored by assistive technologies.

Use links for navigation and a submit button for a form. The
sign-in example checks the email format and required fields
locally. It does not authenticate a user or send credentials.
