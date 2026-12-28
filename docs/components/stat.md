# Stat

Stat shows key numbers, such as revenue or sign-ups, with a title, an
optional description, and an optional figure.

## Source Copy

```bash
dxui add stat
```

## Crate Feature

```toml
dioxus-shadcn = { version = "0.11", default-features = false, features = ["stat"] }
```

## API Surface

- `StatGroup`
- `StatGroupOrientation`
- `Stat`
- `StatTitle`
- `StatValue`
- `StatDescription`
- `StatFigure`
- `stat_group_class`
- `stat_class`
- `stat_title_class`
- `stat_value_class`
- `stat_description_class`
- `stat_figure_class`

```rust
rsx! {
  StatGroup {
    Stat {
      StatTitle { "Revenue" }
      StatValue { "$45,231" }
      StatDescription { "+20% from last month" }
    }
  }
}
```

The default horizontal group scrolls sideways when space is tight.
Each stat fits within the group's width. Set `orientation` to
`StatGroupOrientation::Vertical` for a single stacked column.
Labels and values wrap, so keep units short. A `StatFigure` sits
beside the text and moves below it when the stat has less than
12 em of content width. Let groups of buttons wrap with `flex-wrap`.

## Accessibility Notes

`StatGroup` is a `dl`, each `Stat` a `div` in it, `StatTitle` a `dt`, and the
value, description, and figure `dd`s, so assistive technology reads each
value with its title. Keep `Stat` inside a `StatGroup` and the title first.
Mark a decorative figure icon `aria-hidden` (see
[RFC 0059](../rfcs/0059-display-components.md)).

Give each horizontal list a short `aria-label`. Tab to the list
and use the left and right arrow keys to scroll. Use `tabindex: "-1"`
only when the list needs no keyboard scrolling. Vertical lists
have no tab stop by default.
