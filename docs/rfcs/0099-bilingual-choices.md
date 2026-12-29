# RFC 0099: Bilingual Choices

- Baseline: `611092e7`, Dioxus 0.7.10, published Web consumers on 0.11.0
- Work: [M244](../../TODOs.md#m244-bilingual-choices)

## Reproduction

At 320 px in the optimized M243 site, choose Touch and click 20 px
below the center of Email. Chromium checks Push instead. The same
press on Free leaves Pro selected and pressing the small switch
toggles Wi-Fi. Consecutive centers are 28, 28 and 34 px apart. The
checkbox sizes and billing periods also collide when they wrap.
The settings and card rows pass the same test.

The [Touch decision](0078-touch-density.md#impact) anticipated overlapping
targets. Both WebKit and Chromium report a 44 px pseudo-element even for
the failing rows. Measuring its height alone misses the error. Repeating
the Free test with the two buttons directly in the default grid and the
default 8 px gap still hits Pro. A 28 px gap between 16 px buttons hits
Free. Verify this separately on rendered crate and source components.

## Decisions for this version

1. Reserve at least 44 px between control centers under Touch. For aligned
   controls with a 12 px gap, use a 32 px minimum row height. Keep the visible
   sizes and other densities. Preserve IDs when translating both checkbox
   examples. Test the native mixed state, disabled neighbor and add-on count.
2. The library owns the default RadioGroup grid. Give it a 28 px Touch
   gap in both axes before applying caller classes. Keep explicit gaps,
   the class helper and other densities compatible. Exercise direct
   items, keyboard navigation and disabled neighbors in both installs.
   Check the checkout block's explicit shipping rows too.
3. Apps own custom layouts. Make vertical and wrapping radio rows work
   with 0.11.0 and the development version. Keep stable values and one
   tab stop in controlled and uncontrolled groups. Translate group names,
   descriptions, price units and summaries along with labels.
4. Keep the switch track sizes and the settings card layout. Test label
   and keyboard activation, optional channel counts including zero and
   one, and the required security setting across language changes.

## Acceptance

Use the existing nine-point `hitGrid` browser check on all seven examples
in both languages at 320 px, including disabled controls. Click the edge
that used to activate a neighbor and verify state. Exercise the same
checks on the optimized Pages artifact and test isolated copied examples
and crate installs under strict CSP. Record bundle cost and tested
platforms. Revisit the shared hit area only if the checks still fail on
properly spaced controls. No new public props or dependencies are needed.

## Checkout reproduction and result

Create a fresh Dioxus Web app, run `dxui init --copy` and `dxui add checkout`
and wrap `CheckoutBlock` in `DensityProvider` with `UiDensity::Touch`.
Compile the generated Tailwind input. At 390 px in Chromium, the lower
three points on Standard hit Express. A click at the bottom midpoint
changed the demo total from $84 to $96. The block sets its own `gap-3`
so the library default alone cannot fix it.

Applying `density_control_class(use_density())` to the shipping rows
keeps that gap. In a second fresh installation under strict CSP, all
nine points on Standard hit Standard at 320, 390 and 1280 px. Clicking
the lower midpoint kept the total at $84 and ArrowDown selected Express
at $96. Existing source copies need to adopt this change separately.

## Browser results

The M244.4 standalone review uncovered a second failure on the indented
checkbox rows. Chrome 159 adjusted the lower right tap on Select all to
Email and the upper left tap on Email to Select all. The DOM hit test
and coordinate mouse clicks were correct. Record the delivered click
with the browser helper `tapTargets` to distinguish the two checks.
At a 320 px viewport, keeping the 32 px row and varying the grid gap
from 12 through 16 px in both languages reproduced both misses at 12,
13 and 14 px. Gaps of 15 and 16 px passed. Use `gap-4` for this grid
in Touch only and guard the measured 47 px minimum between the offset
centers. The other aligned controls passed without this adjustment.

The first spacing change fixed the collisions but left the outer edge
of the first checkbox outside the example. Site padding hid this defect.
The final check requires all 44 px to fit the example itself as well as
testing nine points per control. The Switch example centers the three
track sizes in a 52 px column. Checkbox and RadioGroup reserve space at
the start of each row.

At 320 px in Chromium and WebKit on macOS, all 27 controls passed the
DOM hit test in both languages. For the additional touch simulation,
run `tapTargets` on the enabled controls inside each preview after
selecting Touch. All 828 taps reached the intended controls in Chrome 159
and WebKit 26.5, nine points per control across 23 enabled controls in
both languages and both browsers. Playwright's bundled Chromium 149
headless shell exited with SIGBUS during this extra sweep on macOS.
The standard site checks and both `verify:controls` fixtures ran with
the bundled browser.

The seven examples passed 504 layout checks at 320 px across both languages and 36
theme options. After interaction, 36 axe and contrast checks passed in
Chromium at 320, 375 and 1366 px in light and dark mode. Physical devices,
native WebViews and Firefox were not tested.

In the [catalog comparison](../roadmap.md#bilingual-overlay-examples),
the matching Latin string count fell from 119 to 112. All seven changed
examples now localize their controls and accessible names.

Compared with the M243 English pages at 320, 375 and 1280 px, the
27 controls retained their visible sizes and initial states through
Default, Touch, Compact and back to Default. On the two narrower pages,
the longer explanation of notifications for mentions and replies wraps
and shifts the settings rows below it.

## Installation checks

Run `npm run verify:example-installs -- --clipboard` with `checkbox_basic`,
`checkbox_cards`, `radio_group_basic`, `radio_group_cards`,
`radio_group_horizontal`, `switch_basic` and `switch_settings`. Repeat
with `--copy`. Both modes passed the English and Chinese clipboard
checks and built seven isolated examples on the host, five also on WASM.

Following the [published version check](0095-bilingual-overlay-examples.md#published-version-check),
select Chinese and Touch before copying the entry point and source.
All 14 fresh Web projects built and passed the 320 px interaction
checks under strict CSP with the 0.11.0 crate or a 0.11.0 CLI copy.
After the last spacing adjustment both standalone Checkbox state
projects passed all 54 simulated Chrome taps each. The examples supply
their own row classes so they work on the published version. The new
default radio spacing and checkout fix require the development code.

## Delivery cost

Run `npm run verify:scoped-css` to compare the scoped and broad builds.
The Button-only scoped stylesheet remains 4,969 bytes. For a separate
copy measurement, initialize a fresh `dxui init --copy` project and run
`dxui add radio-group` without app classes. Swap just the RadioGroup
template between `611092e7` and `cb40b0f8`, compiling Tailwind in a
fresh directory for each run. With the same Lightning CSS minification
and gzip level 9 the output grew from 3,383 to 3,391 bytes.

The optimized site entry totals 1,529,325 bytes at gzip level 9. WASM
accounts for 1,466,112 bytes, JavaScript 23,532 and CSS 39,681. That
is 7,343 bytes above M243. Consumers do not ship the site catalog.
