# Bubble

Bubble provides provider-neutral message surfaces and reaction placement for
chat or activity UIs.

## Source Copy

```bash
dxui add bubble
```

## Crate Feature

```toml
dioxus-shadcn = { version = "0.12", default-features = false, features = ["bubble"] }
```

## API Surface

- `Bubble`
- `BubbleGroup`
- `BubbleContent`
- `BubbleReactions`
- `BubbleVariant`
- `BubbleAlign`
- `BubbleReactionSide`
- `BubbleReactionAlign`
- class helpers for every part

## Text and reactions

Use `bubble` on its own for a short exchange. Place the text
in `BubbleContent` and each reaction in a separate child of
`BubbleReactions`. `side` controls visual order above or below
the text. Keep a meaningful reading order in the markup.

In the current source the bubble fits the wider of the text and
reactions. Use `w-full` on `Bubble` to align reactions across the
whole row. Long identifiers break inside the surface and reactions
wrap onto another line.

With 0.11.0 add `w-fit` to `Bubble` and `ms-auto` for end alignment,
`wrap-anywhere` to `BubbleContent` and `flex-wrap wrap-anywhere`
to `BubbleReactions`. Refresh `bubble.rs` and rebuild Tailwind
to pick up the defaults in an existing copy.

## Accessibility Notes

Bubble variants are visual only. Destructive, warning, or status meaning must
also be visible in text or surrounding context. Reaction buttons or icon-only
content need accessible names from the app.

## Ownership Boundaries

Bubble owns only the framed content surface, alignment, variant styling, and
reaction placement. Avatar, sender name, timestamp, delivery state, row-level
actions, markdown parsing, code rendering, and rich content sanitization stay
app-owned or belong to higher-level message composition.
