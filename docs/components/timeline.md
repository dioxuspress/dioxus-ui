# Timeline

Timeline lists events in order along a connector line, with an optional time
and a marker for each.

## Source Copy

```bash
dxui add timeline
```

## Crate Feature

```toml
dioxus-shadcn = { version = "0.11", default-features = false, features = ["timeline"] }
```

## API Surface

- `Timeline`
- `TimelineOrientation`
- `TimelineItem`
- `TimelineTime`
- `TimelineMarker`
- `TimelineContent`
- `timeline_class`
- `timeline_item_class`
- `timeline_time_class`
- `timeline_marker_class`
- `timeline_content_class`

```rust
rsx! {
  Timeline {
    TimelineItem {
      TimelineTime { datetime: "2026-10-05", "Oct 5" }
      TimelineMarker {}
      TimelineContent { "Published the field guide" }
    }
  }
}
```

`TimelineOrientation::Vertical` puts the date beside the marker by
default. Use `Horizontal` for a few short milestones with dates above
the markers and labels below. The line joins adjacent markers. Pass
an icon to `TimelineMarker` to replace the dot. A 1 rem icon fits the
marker column. Use `text-success` for a completed event.

In the development version, lists narrower than 24 em show the date
above its description in both orientations. The layout follows the
list width, including inside sidebars. Version 0.11.0 keeps the
requested orientation at every width. To update a source copy, review
custom flex and grid classes, refresh `timeline.rs` and rebuild Tailwind.

## Accessibility Notes

`Timeline` renders an `ol` with one `li` per event. Use `aria_label`
to distinguish multiple lists. Give `TimelineTime` a machine-readable
`datetime` and a visible date or time in the reader's language. Omit
it for undated entries. The marker is `aria-hidden`, so put the
status in the text too (see [RFC 0059](../rfcs/0059-display-components.md)).
