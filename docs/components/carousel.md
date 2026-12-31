# Carousel

Carousel provides slide composition parts and pure index helpers. The
`Carousel` root owns the selected slide, or follows `index` when the app
controls it; the parts show it and step it on clicks and arrow keys. It does
not own gesture recognition, autoplay, or scroll snapping.

## Source Copy

```bash
dxui add carousel
```

## Crate Feature

```toml
dioxus-shadcn = { version = "0.11", default-features = false, features = ["carousel"] }
```

## API Surface

- `Carousel`
- `CarouselViewport`
- `CarouselContent`
- `CarouselItem`
- `CarouselPrevious`
- `CarouselNext`
- `CarouselIndicator`
- `CarouselOrientation`
- `CarouselStep`
- `carousel_next`
- `carousel_previous`
- `carousel_can_go_next`
- `carousel_can_go_previous`

## Slide Changes

`Carousel` owns the selected slide
([RFC 0077](../rfcs/0077-component-owned-state.md)). Give it the number of
slides in `count`, and each `CarouselItem` and `CarouselIndicator` its
`index`. The root starts at `default_index`, or follows `index` when the app
controls it; `on_index_change` hears every change the user makes:

```rust
rsx! {
  Carousel { "aria-label": "Featured", count: 3,
    CarouselViewport {
      CarouselContent {
        for slide in 0..3 {
          CarouselItem { key: "{slide}", index: slide, "aria-label": "{slide + 1} of 3", "Slide {slide + 1}" }
        }
      }
    }
    CarouselPrevious {}
    CarouselNext {}
  }
}
```

- Previous and Next step the index and disable themselves at the ends, unless
  `looping` is set; `disabled` disables either one as well. An indicator
  selects its slide and sets `aria-current` while it is selected.
- Each item translates by `index` times its own size, so `basis-1/2` and other
  multi-item views work without measurement. The transition is turned off for
  reduced motion. The development version also disables slide and control
  transitions inside `data-dxui-motion="off"`. The selected index still changes.
- Keep the items the same size along the direction of travel. For vertical
  tips that wrap, use `grid grid-cols-1` on the content and
  `col-start-1 row-start-1` on every item. Set `style: "translate: 0 {index * 100}%;"`
  on each item to place it below its predecessor. The tallest tip sets
  the shared height. See the [vertical example](../../site/src/examples/carousel_vertical.rs).
- `CarouselContent` sets the index as the `--dxui-carousel-index` style
  property, which merges with a passed `style`. Items own the `transform`
  style.
- ArrowLeft and ArrowRight step a horizontal carousel, ArrowUp and ArrowDown a
  vertical one, while focus is anywhere inside the root, including fields in a
  slide. The development version leaves composing keys to the input method.
  On the Web, set `dir="rtl"` on the root or an ancestor to advance
  with ArrowLeft and go back with ArrowRight. Vertical keys stay the same.
  Refresh `carousel.rs` and rebuild Tailwind to get the new direction
  and forced-color styles in an existing copy.
- The parts must be inside `Carousel`; otherwise they render nothing and log
  which root they are missing.
- Global and element attributes pass through every part. A passed
  `aria-label` replaces the English default on Previous, Next, and
  Indicator, so each indicator can say which slide it shows.
- Off-screen slides stay in the Tab order and the accessibility tree. When
  slides hold focusable content, pass `inert` to the slides that are not on
  screen.

## Accessibility Notes

In the development version, Touch reserves 18 px on every side of
each 8 px indicator. Adjacent centers stay at least 44 px apart in
a flex row or column. Explicit margin classes still win. On 0.11.0,
pass `class: "m-4.5 shrink-0"` to each indicator under Touch. Four
indicators and two buttons need 264 px before gaps. Put the indicators
on their own line when space is tight.

The root uses region semantics with `aria-roledescription="carousel"`. Items
use slide group semantics. Previous and next controls are native buttons with
disabled state. Apps should name the region and each slide, such as "2 of 5", through
`aria-label`, and name each indicator. Pass localized `aria-roledescription`
values on `Carousel` and `CarouselItem`. The development version also
replaces the default descriptions in server-rendered HTML.
