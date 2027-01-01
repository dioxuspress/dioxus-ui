# Typography

Typography provides styled semantic text composition parts. It does not parse
Markdown or manage heading hierarchy.

## Source Copy

```bash
dxui add typography
```

## Crate Feature

```toml
dioxus-shadcn = { version = "0.13", default-features = false, features = ["typography"] }
```

## API Surface

- `TypographyProse`
- `TypographyH1`
- `TypographyH2`
- `TypographyH3`
- `TypographyP`
- `TypographyLead`
- `TypographyMuted`
- `TypographyBlockquote`
- `TypographyInlineCode`

## Long words and inline code

In the current source `TypographyProse` allows long words to
break. `TypographyInlineCode` keeps a short expression together
and wraps a long identifier inside the code box. Use `class: "inline"`
to let the box split across lines.

For 0.11.0 use `wrap-anywhere` on the prose and
`inline-block max-w-full wrap-anywhere` on the code. Source
copies can refresh `typography.rs` and rebuild Tailwind.

## Accessibility Notes

Typography parts use native text elements where practical. Apps own heading
order, document outline, rich text parsing, and generated content semantics.
