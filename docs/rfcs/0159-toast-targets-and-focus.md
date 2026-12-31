# RFC 0159: Toast targets and dismissal focus

- Baseline: `9a60b05f`, Dioxus 0.7.10 and published 0.11.0
- Work: [M304](../../TODOs.md#m304-toast-targets-and-dismissal-focus)

## Evidence

Open `/components/toast?lang=en` at 320 by 560 px and select Touch
on both examples. In Chrome 159 and WebKit 26.5 the empty region
intercepts a hit at (160, 555). Open each example and sample nine
points at offsets of 0 and ±21 px from each button's center. Undo
passes in all 33 presets. Close misses corners in 28, Info in 24.
At double text the close target passes, but the right edge of
“Build succeeded” extends 22.73 px into it. Right-aligned text
overlaps by 12 px at normal size and 24 px at double size.

Wrap each preview in a form and count prevented submits. Enter on
Archive message or Success submits once. Closing with the keyboard
leaves focus on the body. Changing language leaves the triggers,
messages and dismissal feedback in English.

## Decisions for this version

1. Fix the default classes in the crate and Toast template together.
   Pass clicks through empty space, keep open messages interactive
   and reserve the close target's width at Touch density. Use the
   same square hit area as Attachment inside the rounded control.
   Exercise the original demos against these defaults before changing
   the recipes. Keep class overrides and the public API intact.
2. Localize both examples and the copied apps. Declare non-submit
   buttons and expose the current placement. Keep the notification
   mounted across a language change. Return focus to its trigger on
   explicit dismissal only. A timeout must leave outside focus alone.
   Use a labelled button for a translated close action on 0.11.0,
   where `ToastClose` has a fixed English accessible name.

## Acceptance

Check default, Touch and custom classes with SSR, the CLI parity
and generated fixture tests and a browser. Repeat the geometry
check at 100% and 200% in both directions. Run `npm run verify`,
`npm run verify:site -- --navigation` and
`npm run verify:example-installs -- --run toast_undo toast_variants`.
Repeat the installs with `--copy`. Test both languages under strict
CSP with the published crate and CLI, including pause and timeout.

## Shared defaults

The new SSR test failed on the old viewport. The crate and template
now keep the 28 px close button at default density and add a square
hit area inside the rounded 44 px button at Touch density. The
content column ends 4 px before the button, or 8 px at double text.
Custom padding and target classes still win.

With the original examples and updated defaults, Chrome and WebKit
each accepted all nine points on both close buttons in 33 themes and
18 simulated taps on the default theme. The empty region let the
bottom hit through. Info still missed a corner in 24 presets.

For a scrolling control, duplicate the message in the DOM and set
each title to an unbroken 240 characters. Both messages still fit
within 560 px. At 1,200 characters the stack scrolls vertically
without horizontal overflow and focusing its last button brings it
into view. `npm run verify:runtime-interactions -- --csp` passed
all 59 fixtures, including the Touch title and close target check.

## Center placement

The new example test exposed another placement bug. The Top center
toast at 320 px and double text was only 85.76% visible. At normal
size the full-width region starts 29 px from the left in LTR and
29 px outside the left edge in RTL. Both browsers reproduce it at
320, 480 and 639 px. At 640 px the existing wide layout centers it.

Both center placements omit a horizontal inset below the breakpoint.
Setting the left inset to zero puts the message between x=16 and
x=304 at 320 px in either direction. Apply it to both defaults
in M304.2 and keep a narrow Top center override in the example
for apps using 0.11.0.

The Rust test failed on the old top inset classes. With the example
override removed in the browser, Chrome and WebKit each centered
the region in 28 cases covering 320, 375, 480, 639, 640, 768 and
1366 px, two text sizes and both directions.

Repeat with the CSS compiled by each published install. For this
control, remove the shared `left-0` class and put the region inside
41 px of inline padding. At 320, 639, 640 and 1366 px each engine
passed 32 placement checks. Removing the example override displaced
all 16 narrow cases by 41 px. The wide cases stayed centered.

## Examples

The old Undo example failed the archive region name check. The
old Info button missed its lower left corner under the acid preset.
Use more inline padding for the short severity labels. The preset
gate now opens Info and checks both targets. Chromium passed the
contrast and axe checks on the Toast page in all 33 themes in both
languages.

Use the selected variant index for the open notification and keep
the placement buttons keyed by position. Switching languages with
a warning open preserves its timer identifier and selected placement.
Manual dismissal returns focus to Warning. Timeout closes an archive
notice without moving focus from Success. The Undo example uses one
callback and translates the stored reason when the language changes.

At 320 px with double text and 1366 px with normal text, each browser
passed 16 keyboard cycles through the triggers, placement controls
and actions in both languages and directions. Use Alt+Tab in WebKit
on macOS. Wrap both previews in forms and check 320, 375, 480, 640,
767, 768, 1024 and 1366 px at 100%, 150% and 200% in both directions
and languages at all three densities. Each browser passed 576 layouts,
4,320 Touch hit points and 480 simulated taps without submitting.
After each keyboard cycle all nine points on the restored trigger
were reachable without scrolling.

## Styles

Both recipes select only Toast and Button. Compare open and closed
states at 206 and 700 px, in both directions with forced colors on
and off. Sampling during a font size transition moved the fixed
viewport by 0.34 px. After fonts and transitions settled, the full,
scoped and source-copy scans matched exactly. Removing `toast.rs`
from the scoped scan broke the fixed layout in both examples.

| Example | Full CSS | Scoped CSS | Copied CSS |
| --- | ---: | ---: | ---: |
| Undo | 19,368 | 5,799 | 5,736 |
| Severity and placement | 19,424 | 5,858 | 5,793 |

Sizes are bytes at gzip level 9. The optimized site's JS, Wasm
and CSS together grew from 1,780,091 to 1,784,399 bytes. CSS
grew from 45,558 to 45,593 bytes.

## Delivery

Both modes passed native compilation and the local install checks.
The English and Chinese clipboard recipes produced eight apps with
the published 0.11.0 crate and CLI. All ran in Chromium 149 and
WebKit 26.5 under strict CSP. In the Chinese 0.11.0 apps,
focus Undo for 5.25 seconds, longer than the countdown. The notification
stayed open in Chromium 149 and WebKit 26.5 in both modes. Moving
focus out resumed the countdown and produced the timeout feedback.

The optimized Pages build passed `npm run verify:site-pages` and
`npm run verify:site -- --navigation --webkit-search`. All 117 routes
fit at 320 and 375 px in both languages. The build reported a version
mismatch between dx 0.7.12 and Dioxus 0.7.10. Native WebViews and
screen readers were not tested.
