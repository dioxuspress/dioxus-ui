# RFC 0206: Text field visibility

- Baseline `5b85073a`, Dioxus 0.7.10
- Work in [M351](../../TODOs.md#m351-text-field-visibility)

## Evidence

At 320 × 568 with 200% text and Touch, center Message on
the Textarea page. Tab once. The next field spans y = 524 to
652. Tab again and reverse with Shift+Tab. The same field now
starts at y = 15 under an 81 px sticky header. Reversing on
Input also hides part of the compact field. The focus rings
from [RFC 0205](0205-text-field-focus.md) follow the controls.

## Decision for this version

At 320 and 768 px both Chrome 159 and WebKit 26.5 still clip
fields with a header-sized scroll margin and a 5 px bottom
margin. A 6 rem bottom margin also leaves failures.

Use the site's existing preview focus handler. On Input and
Textarea wait for native scrolling, then move only enough to
show the field, its 2 px outline and 2 px gap. Check the active
element again before scrolling. If the editor is taller than
the available space, preserve the browser's caret position.
Keep the existing behavior on forms elsewhere. The header
belongs to the site, so leave the crate and CLI unchanged.

## Acceptance

Measure every forward and reverse Tab stop before any manual
scroll or pointer interaction. Include large text, both languages
and directions, forced colors and macOS WebKit. Verify that a
visible field stays put and a stale callback cannot scroll the
next field. Check the optimized Pages build under strict CSP.

## Browser results

The new check failed on the first Tab in Chromium 149 with
84 px of the field below the viewport. With the change, the
128 px field now starts at y = 436 on Tab and y = 85 on
Shift+Tab. The bottom edge at 564 and the header edge at 81
both leave room for the focus indicator. The page can still
scroll the label out of view. The field retains its accessible
name.

Chrome 159 passed 1,200 forward and reverse Tab stops, including
light and dark forced colors. WebKit 26.5 passed 400. Both
covered English and Chinese, LTR and RTL, 100% and 200% text
and widths of 320, 375, 530, 768 and 1366 px. The smallest
clearance was 4 px. The checks only centered the first field.

In each engine, place each of the eleven enabled fields across
the five previews 10 px behind the header and then 10 px below
the viewport. Focus with `preventScroll`. All 44 checks per
engine passed across the two languages. In a separate 200 checks
per engine, scrolling stayed unchanged for visible fields,
immediate focus changes and editors set to 150vh.

## Cost

At gzip level 9, optimized Pages JS, Wasm and CSS together
increased from 1,846,157 to 1,846,229 bytes. CSS stayed at
49,336 bytes. No crate, CLI template or copied example changed.

## Verification

Set `PAGES` to the directory containing the optimized `404.html`.
Run `npm run verify:site -- --artifact "$PAGES" --pr --webkit-search`.
The field check passed in Chromium and WebKit. All 117 routes
fit at 320 and 375 px in English and Chinese under strict CSP.
The 806 workspace tests, formatting,
Clippy, registry, template parity and `npm run verify` passed.
The final snippets and manifests match all eight published
0.11.0 apps tested in [M350](0205-text-field-focus.md).

The build still reported dx 0.7.12 with Dioxus 0.7.10 and the
`block` 0.1.6 compatibility warning. Tests used simulated touch
and forced colors. Physical devices, native WebViews and screen
readers remain untested.
