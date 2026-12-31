# RFC 0200: Breadcrumb link focus

- Baseline `16aa05b7`, Dioxus 0.7.10
- Work in [M345](../../TODOs.md#m345-breadcrumb-link-focus)

## Evidence

Select Pastel at 375 × 660 and tab through the six links in the
two examples. In Chromium 149 every focus indicator measures
1.37:1 against the surrounding background in English and Chinese.
At 320 px in Chrome 159 and WebKit 26.5, `getAnimations()` reports
an outline color transition even with reduced motion or
`data-dxui-motion="off"`. The transition takes 150 ms.

At 320 × 568, tap nine points at offsets of 0 and ±21 px from
the center of each link. Prevent navigation but record which
anchor received the click. The two languages give 108 taps per
theme. With a 4 px system radius every tap reaches its link.
With a 12 px Pastel radius Chrome misses 26 and WebKit misses 14.

## Decision for this version

Give `BreadcrumbLink` an immediate two-pixel outline using
`--dxui-focus` with the foreground fallback. Honor both motion
preferences and keep the normal hover transition. Keep inline
sizing under app control. The examples own the rounded 48 × 44 px
minimum targets, so cover their corners with a transparent
pseudo-element inside the link. Preserve the visual radius.
Use the same focus and motion rules in snippets for 0.11.0.

## Acceptance

Verify ordinary and current links, custom colors and both motion
preferences with scoped CSS and no example classes. Check the six
links in both languages and directions with double text, 33 themes,
forced colors and simulated touch. Keep three distinct navigation
names, current pages, destinations and long word wrapping. Exercise
both examples in both install modes under strict CSP.
