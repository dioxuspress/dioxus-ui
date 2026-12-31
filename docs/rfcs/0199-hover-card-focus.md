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

## Implementation

The Rust override test, isolated style check and site test all
failed on the previous classes. A focus-visible outline now
replaces the ring in `hover_card_content_class`. The class merge
still lets a caller replace just the color. No event handler,
tab index, role, prop or dependency changed.

The example supplies its own link and summary styles. On the
panel it also cancels the ring and restores a solid outline for
0.11.0. Keep those overrides until the released crate and CLI
both pass the scrolling test without them.

## Browser results

In Chromium 149, center the link at 320 × 320 with 200% root
text. Use Tab to reach the card and then the summary. Sample
the middle of the left edge of each focus indicator against the
background 5 px outside the element. The minima across all 33
presets were identical in English and Chinese.

| Focus target | Before | After | Presets below 3:1 |
| --- | ---: | ---: | ---: |
| Profile link | 1.37:1 | 5.45:1 | 11 → 0 |
| Scrolling card | 1.36:1 | 5.40:1 | 11 → 0 |
| Project details | 1.37:1 | 5.45:1 | 11 → 0 |

Pastel had the lowest initial contrast. It now measures 17.94:1
on the card and 18.10:1 on both controls. The text contrast and
axe checks reported no findings on the page after closing the card.

The scoped fixture uses navy for the foreground, maroon for the
content and white for the ring. Tab shows a navy outline. Setting
`--dxui-focus` to green turns the outline green. Chromium 149 and
WebKit 26.5 also passed 132 scoped checks each across the presets,
both directions and two text sizes. WebKit skips the scrolling
panel on Tab, so its separate style check focused the panel
programmatically with a test-only negative tab index.

The optimized site passed 240 combinations in Chrome 159 and 80
in WebKit 26.5. Test English and Chinese, LTR and RTL, 100% and
200% text, 320 and 568 px heights and widths of 320, 375, 530,
768 and 1366 px. Chrome also covered both forced palettes. In
30 cases Tab entered a scrolling panel. End and Home reached
opposite limits and Escape returned to the link. In the other
cases Tab went straight to the summary. All 640 simulated taps
opened or closed the disclosure with the same localized text.

## Cost

`dxui add hover-card` still writes 15 Rust files including `mod.rs`.
Only `hover_card.rs` changed. The isolated fixture renders an open
card containing the word Profile. Compressed sizes use gzip level 9.

| Bytes | Before | After |
| --- | ---: | ---: |
| Hover Card source | 6,245 | 6,230 |
| All copied Rust files | 166,825 | 166,810 |
| Sample HTML | 740 | 725 |
| Sample HTML, gzip | 392 | 383 |
| Scoped CSS, gzip | 4,176 | 4,159 |
| Site CSS, gzip | 49,231 | 49,231 |
| Site JS, Wasm and CSS, gzip | 1,844,461 | 1,845,190 |

The site includes the bilingual instructions and downloadable
example. Its CSS stayed byte-identical.

## Verification

`cargo test -p dioxus-shadcn --no-default-features --features hover-card --lib`
passed 22 tests. All 803 workspace tests, formatting, Clippy,
registry, template parity, `npm run verify`, scoped CSS, generated
fixtures and class merging passed. Hydration and the 62 strict
CSP interaction fixtures also passed.

Run `npm run verify:example-installs -- --run hover_card_profile`
and repeat with `--copy`. Both local modes passed native and Wasm
checks, bilingual clipboard checks and Web execution under strict CSP.

Copy each language from the optimized site and use the published
0.11.0 crate or CLI. All four apps passed in Chromium 149 and
WebKit 26.5 under strict CSP. Set the maximum height to 54 px to
force overflow with the older placement code. Chromium showed
the custom outline, retained an outline in forced colors and
scrolled with End. WebKit tabbed to the disclosure.

Motion, both control fixtures and the normal interaction suite
passed. All 117 Pages routes fit at 320 and 375 px in both
languages. The build reported dx 0.7.12 with Dioxus 0.7.10 and the
`block` 0.1.6 compatibility warning. Touch and forced colors were
emulated. No physical devices, native WebViews or screen readers
were tested.
