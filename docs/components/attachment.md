# Attachment

Attachment provides provider-neutral file preview rows, cards, and actions for
message or upload interfaces.

## Source Copy

```bash
dxui add attachment
```

## Crate Feature

```toml
dioxus-shadcn = { version = "0.11", default-features = false, features = ["attachment"] }
```

## API Surface

- `Attachment`
- `AttachmentGroup`
- `AttachmentMedia`
- `AttachmentContent`
- `AttachmentTitle`
- `AttachmentDescription`
- `AttachmentActions`
- `AttachmentAction`
- `AttachmentTrigger`
- `AttachmentState`
- `AttachmentSize`
- `AttachmentOrientation`
- `AttachmentMediaVariant`
- class helpers for every part

## Accessibility Notes

`AttachmentAction` and `AttachmentTrigger` render native buttons that take
`onclick` and pass through other attributes. Icon-only actions need an
`aria-label` from the app, such as `"Remove report.pdf"`. Error states must include visible
text in `AttachmentDescription`; color alone is not enough.

`AttachmentGroup` is visual grouping only. Apps own group labels when the group
is focusable or scrollable.

When the extension or status matters, use `class: "whitespace-normal"` on
`AttachmentTitle` and `class: "line-clamp-none"` on `AttachmentDescription`.
Add `wrap-anywhere` to their container so long names can wrap in narrow cards.
On 0.11.0, add `text-foreground` to descriptions and actions on tinted
rows for contrast. The current development version includes it by default.

In the development version, both buttons use `--dxui-focus` for the
keyboard ring and fall back to `--foreground`. A 2 px outline remains
visible in forced colors. Check custom colors against every row tint.
Rows and buttons skip color transitions under reduced motion or inside
`data-dxui-motion="off"`. The states example includes styles for 0.11.0.

When removing a focused row, move focus to the next file action or the
previous one at the end of the list. Keep a control such as Restore available
when the list is empty. After restoring files, focus the first restored action
once its button has mounted.

## Ownership Boundaries

Attachment does not own file upload transport, object URL lifecycle,
drag-and-drop behavior, preview loading, progress values, retry behavior, or
network state. Apps pass those states into `AttachmentState` and render the
appropriate description or actions.
