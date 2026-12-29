# Card

Card groups related content with optional header, description, content, and
footer sections.

## Source Copy

```bash
dxui add card
```

## Crate Feature

```toml
dioxus-shadcn = { version = "0.11", default-features = false, features = ["card"] }
```

## API Surface

- `Card`
- `CardSurface`
- `CardVariant` (`Default`, `Border`, `Dash`, `Primary`, `Muted`)
- `CardSize` (`Xs`, `Sm`, `Md`, `Lg`, `Xl`)
- `CardLayout` (`Vertical`, `Side`, `ImageFull`)
- `CardHeader`
- `CardTitle`
- `CardDescription`
- `CardContent`
- `CardFooter`
- `CardMedia`
- `CardBody`
- `CardActions`
- `CardActionsJustify` (`Start`, `Center`, `End`, `Between`)
- `card_class`
- `card_variant_class`

Use `Card` for a form with a header, content and footer. Put related
buttons in `CardFooter` with `class: "gap-2"`. For media, put
`CardMedia` before `CardBody` in a `CardSurface`. Use `inset: true`
on a vertical image for a padded frame. `ImageFull` puts the body
over the image.

In the development version `Side` stacks below 24 rem of available
card width. Wider cards reserve 12 rem for the image. Footers wrap
unless you set `flex-nowrap`. In 0.11.0 the side layout follows the
viewport. For narrow columns in that version, add `@container/card
flex-wrap` to the surface and `@max-[24rem]/card:w-full!` to the
media. Add `flex-wrap` to footers. Refresh `card.rs` and rebuild
Tailwind when updating a source copy.

## Accessibility Notes

Cards do not add landmarks or interactive semantics. `CardTitle` renders a
`div`, as in shadcn/ui v4. When the title should be a heading, wrap its text in
a heading at the level the page outline needs.

Check text over both light and dark parts of the image. The development
version uses opaque descriptions on Primary and ImageFull and an 85%
scrim. With 0.11.0 use `class: "text-current"` on these descriptions
and `class: "[&>div]:bg-foreground/85!"` on `CardMedia` with an image
or SVG child. Keep decorative illustrations hidden from assistive technology.
