# Message

Message provides provider-neutral chat row layout for avatars, metadata,
content, and footer actions.

## Source Copy

```bash
dxui add message
```

## Crate Feature

```toml
dioxus-shadcn = { version = "0.13", default-features = false, features = ["message"] }
```

## API Surface

- `Message`
- `MessageGroup`
- `MessageAvatar`
- `MessageContent`
- `MessageHeader`
- `MessageFooter`
- `MessageAlign`
- class helpers for every part

## Narrow containers

Use the same `MessageAlign` on `Message` and `MessageContent`.
Put the optional avatar first in the markup on either side. In
the current source, the content moves below the avatar when
there is less than 10 rem left for text. Without an avatar the
content can use the full row. A plain paragraph works with
`message` alone. Add `bubble` for the surfaces in the example.

For 0.11.0 add `flex-wrap` to the row, header and footer,
`justify-start` to the end row and `flex-[1_1_10rem] wrap-anywhere`
to the content. To use the current defaults in a source copy,
refresh `message.rs` and rebuild Tailwind.

## Accessibility Notes

Message does not add list, feed, article, log, or live-region semantics. Apps
own those roles when a transcript needs them. Footer icon-only actions need
accessible names from the app.

## Ownership Boundaries

Message owns row layout, alignment, avatar placement, header placement, content
placement, and footer placement. Sender identity, assistant/user/tool roles,
timestamps, delivery state, markdown parsing, syntax highlighting, streaming,
and provider integration stay app-owned.
