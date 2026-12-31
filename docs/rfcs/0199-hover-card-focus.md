# RFC 0199: Hover Card focus

- Baseline `68dbf708`, Dioxus 0.7.10
- Work in [M344](../../TODOs.md#m344-hover-card-focus)

## Evidence

In Chromium 149 at 320 × 320, center the English profile link.
Focus it and press Tab. At 100% text the next stop is Project
details. At 200% the card has 126 px of content in 102 px of
space. Tab lands on the card and End scrolls 24 px. Both forced
palettes suppress the shadow. The card disables its outline,
so there is no visible indication of where the keys will act.

The profile link and summary already use outlines. Both use the
ring token, which gives only 1.57:1 against Bumblebee's preview.

## Decision for this version

Give `HoverCardContent` a 2 px focus-visible outline in the crate
and copy template. Use `--dxui-focus` with a foreground fallback.
Leave room in the default 4 px gap next to the link. Keep the
surface shadow independent of focus. Use the same colors on the
profile link and disclosure. Check the snippet against 0.11.0.

Keep the native order. An unconditional tab stop would add a
step to every short preview. Leave keyboard scrolling to the
browser. Revisit that choice if the 100% control gains a stop
or the 200% Chromium test can no longer reach the last line.

## Acceptance

Check the two paths and both forced palettes on the site. Measure
the outline against its surroundings across 33 presets, including
Pastel. Check the default and custom colors with only `hover-card`
enabled, preserve caller overrides and compare scoped CSS sizes.
Exercise Escape, the touch disclosure and both languages in the
crate and copied examples. Keep the external link intact.
