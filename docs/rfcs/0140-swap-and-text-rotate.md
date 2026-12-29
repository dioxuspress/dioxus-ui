# RFC 0140: Swap and Text Rotate

- Baseline `7db7f969`, Dioxus 0.7.10 and published 0.11.0
- Work tracked in [M285](../../TODOs.md#m285-swap-and-text-rotate)

## Component defaults

The [320 px check](../roadmap.md#m285-baseline) shows two problems.
Rounded Swap buttons lose part of their Touch area. Limiting the
width of the rotating headline alone conceals part of each long word.

Keep the 44 px control and try the same square hit area as Toggle.
Verify that perspective still permits clicks in every corner. Restore
keyboard focus in forced colors. Constrain the width of each grid and
let long words wrap. Check the scroll size of the layers themselves,
including hidden phrases. Keep explicit class overrides, the existing
motion preferences, independent features and matching CLI templates.

## Examples

Center the three switches on a wrapping row. Show a filled heart when
liked. Give every toggle a stable name and hide decorative icons.
Use the same foreground, accent, focus and border tokens as the site.
Keep the rotating phrase in a fixed position in the headline. Let
readers inspect all phrases with automatic motion turned off. Preserve
state when switching languages. Avoid announcing every automatic tick.

Check English and Chinese at normal and double text size, both directions,
Touch, keyboard, system and local motion preferences, theme contrast,
both installation modes and strict CSP. Test against published 0.11.0
as well. That version treats an interval of zero as 2,500 ms. Check
pause behavior with an actual timer. Repeat the [width survey](../roadmap.md#recheck-at-double-text-size)
on optimized Pages.
