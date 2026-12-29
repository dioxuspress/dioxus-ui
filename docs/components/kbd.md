# Kbd

Kbd provides a styled inline keyboard shortcut hint.

## Source Copy

```bash
dxui add kbd
```

## Crate Feature

```toml
dioxus-shadcn = { version = "0.11", default-features = false, features = ["kbd"] }
```

## API Surface

- `Kbd`
- `KbdSize`
- `kbd_class`

## Long key names

Use one Kbd per key. Group a chord with `dir="ltr"` to keep its key
order in RTL, and let the group wrap below its label. A long key name
can wrap inside its border. The small size uses 0.6875 rem, equivalent
to 11 px at the default 16 px root size. On published 0.11.0 add
`max-w-full wrap-anywhere` to long keys and `text-[0.6875rem]` to small keys.

## Accessibility Notes

Kbd uses native `kbd` semantics. Apps own platform-specific shortcut wording
and should avoid using shortcut hints as the only way to discover an action.
