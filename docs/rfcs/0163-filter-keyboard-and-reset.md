# RFC 0163: Filter keyboard navigation and reset

- Baseline commit `db4d8a62`, Dioxus 0.7.10 and published 0.11.0
- Work in [M308](../../TODOs.md#m308-filter-keyboard-and-reset)

## Evidence

At 320 by 560 px on `/components/filter?lang=en`, press Right on
Rust. Chrome 159 and WebKit 26.5 keep Rust checked. Tab reaches
WASM and Space selects it. Pressing Enter on Clear filter leaves
focus on the document body two frames later. At 200% text the
group needs 151 px and has 142 px. The normal buttons are 32 px
tall. Switching to Chinese leaves both names and the result in
English.

## Decisions for this version

1. Share RadioGroup's existing arrow, Home, End and RTL handling.
   Keep one option in the Tab order and the clear button separately
   reachable. After removing a focused clear button, focus the
   first available option. Respect a refused reset and deliberate
   focus transfers. Preserve button semantics, controlled and
   uncontrolled values and the empty string reset. Allow long labels
   to wrap and keep keyboard focus visible in forced colors.
2. Translate the live example, the copied example and the guide.
   Keep the selected value when switching languages. Show and
   announce the topic name, and fit the controls at 200% text with
   at least 44 px targets.

Keep the single `filter` feature. Share only the roving helper and
its dependencies with source installs. Recheck that choice if
`npm run verify:example-installs -- --copy --run filter_pills`
fails under strict CSP or requires a second component. Check 0.11.0
separately and identify behavior that needs a newer build.

## Acceptance

Check the SSR markup, CLI template parity, generated fixtures,
`npm run verify` and `npm run verify:runtime-interactions -- --csp`.
Include a refusal, a focus transfer, wrapped navigation and a reset
after the options change. Exercise optimized Pages, localized copies,
scoped CSS, keyboard and touch in both directions and languages.

## Shared component

Before the fix, the SSR Tab order and wrapping tests failed. Tab
from Clear reached Rust even with WASM checked. After the fix,
Chrome 159 and WebKit 26.5 both moved to WASM. Clearing after
changing the options focused the new first option without selecting
it. Rejecting the change preserved the controlled value. Moving focus
to a search box or explicitly blurring the button left focus there.
Chrome fires `focusout` before detaching the button. Checking whether
it is still connected in a microtask distinguished removal from blur.

Both browsers passed RTL navigation, Home, End and long labels.
At 206 px and double text, 40 characters without spaces wrapped
inside each button. Chrome kept a solid keyboard outline in forced
colors and disabled transitions with reduced motion.

The `filter` feature now uses the same page script as RadioGroup.
The CLI adds `roving_group.rs`, `element_id.rs` and `script.rs` to
the existing files. Source copies need `serde` and, for Wasm,
`serde_json` and `wasm-bindgen`. The CLI prints these dependencies
and the example manifest includes them.

The workspace passed 764 tests, Clippy and `npm run verify`. When
the generated fixture script and a second workspace run overlapped,
one CLI test failed to start `dxui`. The fixture script, the isolated
test and the full workspace passed in sequence. Registry and template
parity passed. Three server requests produced the same 136 IDs.
After hydration the Filter accepted Left and Space to select and clear.

## Example verification

The first double-text check failed on the old page in both directions.
The new example fits, but a second check in forced colors showed four
identical white options with black borders and text. Moving focus to
Clear left the result text as the only visible selection cue. Keep the
focus outline and underline the checked label in forced colors, both
in the shared style and in the example for 0.11.0.

The new check failed when SSR was checked but had no underline.
With the revised classes, Clear had a solid outline, SSR had an
underline and WASM had neither. The 62 strict CSP interaction
fixtures passed. The count now comes from the rendered targets.
The previous fixed total missed two fixtures before adding Filter.

The demo retains the selected ID on a language switch and announces
its display label. Both guides compiled for Wasm with local and
published packages in crate and source modes. Local installs passed
`npm run verify:example-installs -- --run filter_pills` and the
`--copy` variant, including EN/ZH clipboard and strict CSP checks.
The page passed contrast and axe checks in all 33 presets in English
and Chinese. Native WebViews and screen readers were not tested.

Chrome 159 and WebKit 26.5 each passed 96 layouts at 320, 375,
480, 640, 767, 768, 1024 and 1366 px, in both languages and
directions at 100%, 150% and 200% text. All targets were at
least 44 px in each dimension. Each engine completed 192 taps
and 216 keyboard checks. At 320, 375 and 1366 px the center of
the focused button stayed visible.

The optimized build passed `npm run verify:site-pages` and
`npm run verify:site -- --artifact <pages> --navigation --webkit-search`.
All 117 routes fit in both languages at 320 and 375 px. The isolated
example compiled for native and Wasm targets in both installation
modes. The copied source passed `dxui doctor`.

Copying both languages in both modes yielded four standalone apps
with published 0.11.0 packages. Chromium 149 and WebKit 26.5 passed
the localized names, Space, click, status and reflow checks under
strict CSP. Chromium also displayed the forced colors underline.
On all four apps Right left Rust selected and Clear left focus on
the body. The new keyboard behavior requires the updated crate or
the updated CLI templates.

## Size and styling

Full, scoped and copied CSS gave identical computed styles and
dimensions at 206 and 700 px in LTR and RTL, with forced colors
on and off. Removing `filter.rs` from the scoped scan changed the
group from flex to block. Only the `filter` feature was enabled.

| CSS scan | Bytes at gzip level 9 |
| --- | ---: |
| Full crate | 19,484 |
| Scoped crate | 4,352 |
| Copied source | 4,103 |

The optimized site's JS, Wasm and CSS together grew from 1,794,431
to 1,796,328 bytes at gzip level 9. CSS grew from 45,816 to 45,860
bytes. The build succeeded despite the dx 0.7.12 warning about
Dioxus 0.7.10.
