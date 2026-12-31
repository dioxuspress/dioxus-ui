# RFC 0150: Button label reflow

- Baseline: `5737652f`, Dioxus 0.7.10 and published 0.11.0
- Work: [M295](../../TODOs.md#m295-button-label-reflow)

## Button height

Repeat the [button survey](0149-preview-reflow.md#density-and-icon-control).
In each browser 35 of 1,296 buttons let text extend outside their
edges. Keeping a fixed height and setting `min-height: min-content`
with 0.25 rem vertical padding removed all 35 in Chrome 159 and
none in WebKit 26.5.

Using the current height as the minimum fixes wrapping, but changes
explicit overrides. On a Comfortable medium button in both browsers,
`height: auto` grew from 20 to 40 px and `height: 24px` grew from
24 to 40 px. The Compact equivalents both grew from 32 to 40 px.
The 56 px override and the Touch minimum survived.

Keep the current Button defaults. Use the [documented automatic
height](../components/button.md#api-surface) on long actions and
triggers, allowing for border thickness. Keep the native density
minimum. Check the two icon rows, disabled actions and the File
Input control. Revisit shared sizing if `npm run verify:visual`
and both browser surveys pass with the candidate defaults, including
the overrides above and unchanged desktop dimensions at normal text.

## Open panels

At 320 by 560 px, double text and Touch density, open each
example with Enter. Choose Simulate failure in Sonner.
Both engines give the following English measurements.

| Surface | Available | Observed |
| --- | ---: | --- |
| Release terms | 560 px high | 890 px high, top at −165 px |
| Drawer actions | 476 px high | 1,224 px of content without scrolling |
| Failure notification | 254 px inside the border | 499 px of content clipped |

Let Sonner content and actions wrap within the available space,
including when the icon is absent. Scroll long stacks in the
viewport. Keep the pause, retry and dismissal behavior, allow
caller styles and mirror the defaults in the CLI template.

For the two overlays, bound the examples to the viewport and keep
all actions in the reading order. Use the original type scale and
semantic colors. Give long labels room to wrap and keep the title
clear of the close button. Localize both Sonner examples, keep
the current state on language changes and include layout utilities
needed by apps using the published release.

## Verification

Measure text ranges and scroll dimensions at 320 and 1366 px
in both languages. Check keyboard access, focus return, short
viewports, RTL and Touch. Verify local and 0.11.0 crate and
source-copy installs, optimized Pages, theme contrast and CSP.
Include a failing baseline for the browser checks.

## Sonner results

Run `cargo test -p dioxus-shadcn --no-default-features --features sonner --lib sonner::tests`.
Two new tests failed on the original classes. A third check
caught a 32 px minimum blocking `h-6 py-0`. Use 0.375 rem
minus the border on each side instead. All six tests and both
CLI template checks pass.

Keep the original English example. Run the loading, failure,
retry and success sequence at two widths, two text sizes, three
densities and both directions. Each browser checked 96 states.
The original 499 px failure row now fits within 286 px and
the retry action remains in view. A 72-character token makes
the stack 447 px tall on a 320 px square screen. Focusing Close
scrolls it into view without horizontal scrolling. Repeat with
the final action classes and regenerated CSS. The short action
measures 32 px at normal density and 44 px at Touch.

The runtime check also exercises a 206 by 120 px stack without
an icon, a long identifier and keyboard dismissal. Run
`npm run verify:csp` to include this case.

## Additional label survey

At 320 px and 200% text, walk the text nodes of every visible
preview button. Compare each text range to its button. Ignore
SVG and visually hidden names, including the alignment controls
in Button Group that switch to icons via a container query.
Use computed clipping to identify those hidden labels.

Besides the five vertical failures, both browsers found the
Inspector label 20.4 px outside each horizontal edge in the
right Sidebar example. Its frame shows 204 px of 492 px and
the sidebar itself begins 276 px from the preview start.
Changing the label alone would leave the panel inaccessible.
Handle the two Sidebar layouts together in a separate pass.

## Class overrides

The first flex shorthand left seven avoidable conflicts in
`npm run verify:class-merge`. The focused `flex-1` test reproduced
the conflict. Separate `grow` and `basis-[min(9rem,70%)]` utilities
let the existing merge table remove both. The check now reports
zero false removals and zero avoidable losses. The same 96 states
per browser pass with the final content and action utilities.
All 59 interaction fixtures passed under strict CSP.

## Example results

Run `npm run verify:site -- --artifact <pages> --webkit-search`.
On the original build the first failing range was Review release
terms. The new tests select each density, check the text inside
the buttons and open the two panels at 320 by 560 px with 200%
text. They verify the last action and focus return on Escape,
submit a preset and retry a failed deployment. Switching languages
while an error is visible preserves the failure. After retry,
switching back preserves the running state. The navigation test
now sets its starting language because these checks end in Chinese.

Repeat the RFC 0149 survey on the optimized build. In each of
Chrome 159 and WebKit 26.5, zero of 1,296 buttons overhung their
edges. Of the desktop controls at normal text size, only the 18
measurements of the three translated Sonner controls changed
dimensions. The separate scan across 102 pages in both languages
counted 1,483 visible text buttons in each engine. Only Inspector
in the right Sidebar example exceeded its edges, once per language.

Use Tab in Chrome. On macOS WebKit a control page with two
native buttons after a focusable div skipped both on Tab and
reached both on Option+Tab. Use the latter in that environment.
At double text, tab to each control in both panels in LTR and
RTL. Press End in the terms, accept, reopen and press Escape.
In the drawer, go back from Cancel, archive, reopen and press
Escape. All focused controls fit within the scrollable panels
and focus returned to each trigger. The bottom of the English
action sheet was 570 px below the initial scroll position.

## CSS delivery

Use the five Chinese copies with the local CLI. Compare the
rendered markup with the panels open and with the warning and
failure notifications visible. In a 206 px column with double
text and a 700 px column with regular text, the three scans
matched in both directions with forced colors on and off.
Dropping the component from each scoped scan changed its layout
or styles. The table reports CSS bytes at gzip level 9.

| Example | Full scan | Scoped | Source copy |
| --- | ---: | ---: | ---: |
| Dialog terms | 19,413 | 6,015 | 6,011 |
| Drawer actions | 19,323 | 5,838 | 5,842 |
| Sonner variants | 19,314 | 5,799 | 5,733 |
| Sonner deployment | 19,331 | 5,870 | 5,813 |
| Textarea feedback | 19,306 | 5,428 | 5,325 |

With `npm run verify:delivery`, enabling all 102 features in
the one-Button app added 54 gzip bytes of JS and Wasm in both
runs. The measurement covers a single rendered control.

## Installation checks

Run `npm run verify:example-installs -- --run dialog_scrollable drawer_actions sonner_variants sonner_async textarea_form`.
Repeat with `--copy`. Each run checked the English and Chinese
clipboard text, built five Chinese apps and ran them under strict
CSP. Compare the two modes with the 0.11.0 crate from the registry
and the 0.11.0 CLI in a fresh workspace per language and example.
Select Touch, set the root width to 206 px and double the text.
All 20 installs passed `checkNarrowAction` under strict CSP in
Chromium 149 and WebKit 26.5. All 20 sources,
entry points and manifests match the copies from the final Pages
build. The explicit Sonner classes keep these examples usable on
0.11.0. Existing consumers need the new component or equivalent
overrides to get the layout changes.

The English desktop and Chinese phone checks passed text contrast
and automated accessibility checks for 33 themes on each of the
four component pages. The three assets referenced by the final Pages
HTML grew from 1,744,857 to 1,747,432 bytes at gzip level 9. CSS
accounts for 122 bytes of the increase. The local dx 0.7.12
reported a version mismatch with Dioxus 0.7.10 but produced a
working build. Native WebViews and screen readers remain untested.

## Focus when a notification opens

At 320 by 640 px with double text and Touch, tap Start deploy,
Simulate failure, Retry and Mark succeeded. Focus Dismiss as
soon as the success message appears. Chrome recorded focus 14 ms
before the countdown attached its listeners. The message then
vanished after five seconds with focus still inside. Waiting for
`data-timer` before focusing prevented the failure. WebKit also
delivered a pointer entry that paused the timer in this example.

Use a mutation observer to focus the action on insertion to make
the ordering deterministic. The 0.11.0 crate and source installs
both lost the focused action in Chrome. For the shared Toast and
Sonner timer, check for focus already inside when the countdown
starts. Preserve the remaining time when moving between actions
and resume when focus leaves and the pointer is outside. Keep
the existing timeout, hover, action and close controls and test
the template under strict CSP.

### Timer results

Run `npm run verify:csp`. In the Sonner fixture the button had
focus at timer setup but disappeared by 1,800 ms in Chromium 149
and WebKit 26.5. The timeout is 1,500 ms. Initializing focus from
`document.activeElement` after the frame kept it visible in both
browsers. Moving from Undo to Close after the pointer left a Toast
also kept the countdown paused. The timeout fired after focus left.

Repeat on the two preview fixtures. Focus the first button on
mount or when `hidden` clears. Wait 1,800 ms, focus the trigger
for 880 ms, return to the last action for 1,700 ms and focus the
trigger again. All four runs observed dismissal within 800 ms of
the second exit. The remaining time survived both pauses.

The new CLI copy and the local crate both kept Dismiss focused
past five seconds on the Chinese deployment app and resumed on
exit in both engines. The touch sequence on the optimized site
passed in both languages in Chrome 159 and WebKit 26.5.

For the narrow stack, 80 lowercase letters gave a scroll height
of exactly 120 px in WebKit, equal to the available height. With
160 letters the scroll height reached 219 px. Both engines then
exercised scrolling and keyboard dismissal without horizontal
overflow.
