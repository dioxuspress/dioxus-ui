# RFC 0179: Select keys before the first frame

- Baseline `562691cc`, Dioxus 0.7.10
- Work in [M324](../../TODOs.md#m324-select-keys-before-the-first-frame)

## Evidence

The [M323 keyboard checks](0178-select-combobox-forced-colors.md)
exposed a timing difference on both the previous and current builds.
When the first Arrow Down opens Select and another arrives before
placement, Chromium 149 went to Apple instead of Grape in 47 of
48 trials. With multiple selection, 48 of 48 stayed on Rust
instead of moving to Go. Waiting for the initial highlight passed
all 32 controls across the two examples.

Click the trigger and send Arrow Down followed by Escape in the
first animation frame, before placement. Chromium, Chrome and
WebKit all closed the list with a highlighted row and an
`aria-activedescendant` pointing into hidden content.

## Decision for this version

The listener runs before the first frame. The initial selection
and the observer that clears it on close are both set up later.
When Select receives a key without a highlight, use the same
initial choice as a settled list. Reuse the enabled options already
read for that key. Keep Combobox's empty initial highlight and
the existing focus rules for menus and Command.

Clear an early highlight on the short exit path as on ordinary
close. Keep placement and pointer listeners on their existing
schedule. No extra timer, new state or public API is needed. Ship
the same change in the CLI's shared `listbox.rs`.

## Acceptance

Reproduce both failures before changing the script. Check early
and ordinary keys, disabled options, multiple selection, Enter,
Escape, reopening and Combobox. Run the site in both languages,
both installation modes, strict CSP, hydration and workspace checks.

## Checks and cost

The new [opening frame check](../../scripts/browser-check-support.mjs)
failed on all four original examples. Both Select examples moved to
the wrong option. Both Combobox examples moved to the right option.
All four left a hidden row marked and referenced. The separate strict
CSP fixture also failed. Sending Enter instead of Escape in the fruit
example committed Apple instead of Grape.

The check focuses and clicks the control in the page, then dispatches
the two keys in one frame. It fails if the list is still closed or
has already been positioned. It records the highlighted value before
dismissal and verifies both the row and control after dismissal. The
next ordinary open tests that the control is still usable.

Chromium 149, Chrome 159 and WebKit 26.5 each passed the following
checks on the optimized site.

| Cases per browser | What was checked |
| ---: | --- |
| 86 | Early and settled keys in the four English and Chinese previews, including arrows, Home, End, prefix search, composition and Escape |
| 4 | An early Arrow Down and Enter commits Grape or adds Go alongside Rust in both languages |
| 64 | Two consecutive Arrow Down presses in each Select, 24 rapid and 8 after the initial highlight per example |
| 16 | Up and Down before and after placement with the selection disabled, no selection, all options disabled or an empty list |

The 144 rapid pairs across browsers all reached Grape or Go. These
were Playwright keyboard events. The opening frame checks used
in-page events for precise timing. The final 16 cases per browser
changed the options in the test DOM. Native WebViews, real input
methods and screen readers remain untested.

The optimized site's JS, Wasm and CSS total grew from 1,825,034
to 1,825,110 bytes at gzip level 9. The stylesheet stayed at
47,253 bytes. The build reported the existing mismatch between
dx 0.7.12 and Dioxus 0.7.10.

The final build also passed the 672 display cases in
[RFC 0178](0178-select-combobox-forced-colors.md#checks-and-cost).
All 776 workspace tests, Clippy, registry and template parity,
`npm run verify` and `./scripts/generated-fixture-smoke.sh` passed.
The 62 fixtures passed in both `verify:runtime-interactions` and
`verify:csp`. Hydration preserved all 136 IDs across three requests.
The Pages build passed the 117 static route and 404 checks.
The PR site run with WebKit search passed, including English and
Chinese at 320 and 375 px. The four examples built in crate and
copy modes and ran the same keyboard checks under strict CSP.
Both modes also passed the bilingual clipboard checks.
