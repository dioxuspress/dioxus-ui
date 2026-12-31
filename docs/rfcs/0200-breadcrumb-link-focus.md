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

## Implementation

The first run failed on the missing outline width, motion inside
an opted-out wrapper and all four corners of Home. The link now
uses `focus-visible:transition-none` so the outline appears in
the first frame. Hover still changes the text color. Either the
system preference or `data-dxui-motion="off"` stops that transition.
The scoped fixture checks the foreground fallback and a green
`--dxui-focus` on ordinary and current links.

Only the examples use `relative after:absolute after:inset-0`.
Their links have no border, so the pseudo-element covers the
whole rectangle without extending onto a separator. The app
still owns the link size. The two snippets include focus and
motion classes for 0.11.0. Remove those duplicates when both
released install modes pass the standalone checks without them.

## Browser results

At 375 × 660, sample the top middle of each outline against the
background 5 px above the link in Chromium 149. Across 33 presets
and both languages, the lowest contrast rose from 1.37:1 to 5.45:1.
The number of presets below 3:1 fell from eleven to zero. Pastel
now measures 18.10:1. Text contrast and axe reported no findings.

At that same size, hit testing the six links at nine points in
33 presets and two languages gave 3,564 points. Misses fell from
336 in English and 288 in Chinese to zero. At 320 × 568, record
the actual click destination of each simulated tap, cancelling
navigation. Each row covers 108 taps.

| Browser | Theme | Misses before | Misses after |
| --- | --- | ---: | ---: |
| Chrome 159 | Pastel | 26 | 0 |
| WebKit 26.5 | Pastel | 14 | 0 |
| Chrome 159 | System | 0 | 0 |
| WebKit 26.5 | System | 0 | 0 |

On the optimized site Chrome 159 passed 720 link checks and
WebKit 26.5 passed 240. Test all six links in both languages and
directions at 100% and 200% text, at widths of 320, 375, 530, 768
and 1366 px. Chrome also covered both forced palettes. The links
retained their current-page semantics, visible focus and 44 px hit
areas. Check the viewport and any clipping ancestors when measuring
the outline. The preview's inner wrapper allows visible overflow.

In Chromium 149 each link still animated its text color on hover.
Neither motion opt-out produced an animation. Keyboard focus
produced no animation in any of the three modes.

## Cost

`dxui add breadcrumb` still writes seven Rust files, including
`mod.rs`. Only `breadcrumb.rs` changed. The scoped sample renders
two links, one marked current. Compressed sizes use gzip level 9.

| Bytes | Before | After |
| --- | ---: | ---: |
| Breadcrumb source | 4,577 | 4,771 |
| All copied Rust files | 122,553 | 122,747 |
| Sample HTML | 466 | 854 |
| Sample HTML, gzip | 223 | 305 |
| Scoped CSS, gzip | 3,691 | 3,848 |
| Site CSS, gzip | 49,231 | 49,231 |
| Site JS, Wasm and CSS, gzip | 1,845,190 | 1,845,425 |

The site already uses these utilities. Its CSS stayed byte-identical.

### Adding Breadcrumb to an app with Hover Card

Run `dxui add hover-card` and then `dxui add breadcrumb`. The second
command writes a 4,771 byte file and adds 20 bytes to `mod.rs`.
All five helpers already exist. The total rises from 166,810 to
171,601 bytes. The 104,355 byte class merge table is shared. A
fresh `dxui add breadcrumb hover-card` produces the same tree and
applying the commands again leaves the files unchanged.

Render the two scoped fixtures together. Adding Breadcrumb to
[Hover Card](0199-hover-card-focus.md#cost) brings the minified
CSS from 4,159 to 4,452 bytes at gzip level 9. The 293 byte
difference is for these two samples. Copied Rust source size
does not measure linked Wasm size.

## Verification

`cargo test -p dioxus-shadcn --no-default-features --features breadcrumb --lib`
passed 12 tests. All 804 workspace tests, formatting, Clippy,
registry, template parity, `npm run verify`, class merging,
scoped CSS and generated fixtures passed.

`npm run verify:example-installs -- --run breadcrumb_basic breadcrumb_custom`
and the same command with `--copy` passed. These checks include
bilingual clipboard content and strict CSP. Both examples also
passed native and Wasm compilation in the two modes. Hydration
and motion passed. All 62 interaction fixtures passed normally and
under strict CSP. Both optimized builds produced identical assets.
The Pages PR run passed, including all 117 routes in English and
Chinese at 320 and 375 px.

Copy both examples from the optimized site in each language
and build them with the published 0.11.0 crate or CLI. All
eight standalone apps passed in Chromium 149 and WebKit 26.5
under strict CSP. Check link destinations, keyboard focus,
custom color, motion opt-outs, large corners and double text.

The build reported dx 0.7.12 with Dioxus 0.7.10 and the `block`
0.1.6 compatibility warning. Touch and forced colors were emulated.
No physical devices, native WebViews or screen readers were tested.
