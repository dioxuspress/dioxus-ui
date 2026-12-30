# RFC 0189: Sonner action focus

- Baseline `471b93b8`, Dioxus 0.7.10
- Work in [M334](../../TODOs.md#m334-sonner-action-focus)

## Evidence

At 320 × 568 in Touch, press Enter on Error and Tab to Dismiss.
Chromium 149 shows no outline or shadow in forced colors. Space
removes the focused button. At 320 × 375, Chrome 159 and WebKit
26.5 also lose focus to the body on Start deploy, Simulate failure,
Retry and Mark succeeded. Both text sizes reproduce the loss.

The empty fixed region takes the bottom 32 px of the page. With
44 px of padding on the parent, the top center viewport starts
at x = 44 in LTR and −44 in RTL. In a Touch fixture at ordinary
text size, the rounded SonnerClose misses at least one of nine
points in 28 of 33 presets in both Chromium and WebKit. Retry
passes in all 33.

## Decision for this version

Keep the timer, queue, live regions and public API. Share the
focus styles between the two native buttons in the crate and CLI
template. Keep the square Touch target inside the rounded icon,
anchor centered stacks on narrow screens and pass clicks through
empty space. Preserve scrolling and class overrides.

Let each demo choose where focus goes. On manual dismissal return
to the opener. In the deployment example, Start and Retry enable
Mark succeeded and Simulate failure. Focus the first enabled
outcome. After either outcome, Start deploy is enabled again and
Tab from there reaches the notification actions. Do not move focus
on mount, language change or timeout.

## Acceptance

Test keyboard navigation from the opener, both motion preferences,
forced colors, Touch corners, both writing directions, narrow layouts
and double text. Check a paused countdown and outside focus on expiry.
Measure focus contrast across all presets. Verify scoped CSS without
example styles and both installation modes with bilingual examples,
including 0.11.0. Check hydration, strict CSP and optimized Pages.

## Follow-up experiment

At 320 × 375 or 320 × 568 with double text, focus Success, press
Enter and Tab through Info, Warning and Error. In Chrome 159 and
WebKit 26.5 all nine points on every focused trigger hit the fixed
notification instead. At 1366 × 568 Chromium 149 also missed two
points on Error with double text. Check each stop before advancing.
Keep the floating example on wide layouts and place the message
below its controls when the example has limited space.

## Implementation

The Rust tests failed on pointer handling and the missing outline.
The scoped fixture measured x = 44 instead of 0. The example check
also caught a missing button type. After those fixes the new
visibility test still failed on all nine points of the first trigger.

SonnerAction and SonnerClose use `--dxui-focus` when supplied and
`--popover-foreground` otherwise. A 2 px outline remains visible
in forced colors. The viewport lets gaps pass clicks through to
the page. Individual messages still receive pointer events.

A single-character action had the same missed corners as Close.
An initial `after:inset-0` passed at fractional positions, but
missed both lower corners of the Chinese Retry button in nine
presets at integer positions. The 1 px border leaves only 42 px
for an inset target on a 44 px button. Both controls now reuse
`density_hit_area_class` for a centered square. The scoped CSS
test sets the message padding to 16 px to exercise integer edges.

The variants example uses a container query below 40 em. It keeps
the region mounted as the available width or font size changes.
The deployment example sets a pending focus target only on user
actions. An effect focuses it after the disabled state updates.
The timer takes a separate path. Both recipes use explicit button
types and include focus styles for the published 0.11.0 controls.

## Cost

`dxui add sonner` writes the same 10 Rust files. Only `sonner.rs`
changed, from 15,573 to 15,423 bytes. The total fell from 146,584
to 146,434 bytes. No new feature, crate or script is required.

| Asset | Before | After |
| --- | ---: | ---: |
| Scoped CSS with only `sonner` | 4,846 | 4,926 |
| Broad CSS for the same fixture | 19,291 | 19,291 |
| Optimized site CSS | 47,865 | 47,922 |
| Optimized site CSS, JS and Wasm | 1,830,096 | 1,833,696 |

Sizes are bytes at gzip level 9. The isolated fixture renders
a centered Touch notification with a title, description and both
buttons. Site sizes compare one pair of optimized builds.

## Browser results

In Chromium 149, sampling the top edge of Dismiss against the
message background found 11 of 33 presets below 3:1 before the fix
and none after it. Pastel went from 1.37:1 to 18.10:1. Valentine
had the new minimum of 5.45:1. Both languages passed the text
contrast and axe checks with the error message open.

At double text, Tab reached all four triggers and Dismiss without
obstruction at 320 × 375, 320 × 560, 768 × 568 and 1366 × 568.
At 1920 × 860 with ordinary text the message stayed fixed. Chrome
and WebKit each passed all 25 stops and kept the error message
open when switching to Chinese. Manual dismissal returned focus
to the translated Error button.

In the Chinese deployment example at 320 × 568 with double text,
leave a success message open for 1.9 seconds, then Tab to Dismiss
for 5.25 seconds. It stayed open. After moving focus to Success
in the other example, Chrome and WebKit each resumed the timer
and closed the message about 3.3 seconds later. Success retained
focus.

| Browser | Ordinary | Forced light and dark | Touch targets checked at nine points |
| --- | ---: | ---: | ---: |
| Chromium 149 | 96 | 192 | 144 |
| Chrome 159 | 96 | 192 | 144 |
| WebKit 26.5 | 96 | — | 48 |

The 672 keyboard cases cover both examples, languages, directions,
all three densities, ordinary and double text at 320 × 375 and
1366 × 568. In the deployment example, Tab and Shift+Tab reach
Retry and Dismiss before the retry, success and dismissal sequence.
Chrome and WebKit each passed 264 simulated corner taps on the
Chinese Retry and Dismiss controls across 33 themes. The isolated
Touch buttons also passed 264 checks per engine in Chromium and
WebKit without the examples' styles.

## Verification

All 795 workspace tests passed with all features. The Sonner-only
build passed eight targeted tests. Formatting, Clippy, `npm run verify`,
registry and template parity, generated fixtures, class merging,
scoped CSS and fullstack hydration passed. Both examples passed
native and Wasm checks in crate and source mode. Adding `--run` to
`npm run verify:example-installs` exercised the clipboard and apps
under strict CSP.

The published crate and CLI at 0.11.0 produced eight standalone
apps from the site's clipboard content. Both examples in both
languages and both installation modes passed in Chromium and
WebKit at 320 × 568 with Touch, double text and strict CSP.
Chromium also checked the forced-color outlines.

All 62 runtime fixtures passed with and without strict CSP. Motion
checks passed in Chromium and WebKit. The optimized Pages build
passed the static and mounted checks and the PR suite with WebKit
search. All 117 routes fit at 320 and 375 px in both languages.

The build reported dx 0.7.12 with Dioxus 0.7.10 and a future
compatibility warning for `block` 0.1.6. No physical touchscreen,
system high contrast setting, native WebView or screen reader
was tested for this change.
