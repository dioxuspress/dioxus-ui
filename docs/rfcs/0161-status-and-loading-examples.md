# RFC 0161: Status and loading examples

- Baseline: `4aacdb05`, Dioxus 0.7.10 and published 0.11.0
- Work: [M306](../../TODOs.md#m306-status-and-loading-examples)

## Evidence

Open Status, Spinner and Loading at 320 by 560 px in Chrome 159 and
WebKit 26.5. Switch to Chinese. Both Status examples keep English
text. The three named dots, three spinners and six Loading variants
keep English accessible names. The loading indicators have no
visible captions.

Double the root font size. The three Status dots grow from 6, 8 and
12 px to 12, 16 and 24 px. Their captions still quote the original
pixels. The Spinner row fits the 206 px width. At one eighth of a
turn, its 48 px row has a scroll height of 58 px in Chrome.

Set `data-dxui-motion="off"` on the preview, then test the browser's
reduced motion setting independently. Both stop all three spins and
the ten animations in Loading. Neither stops the Status pulse. The
example adds that animation. The published 0.11.0 Spinner and Loading
sources also lack the development version's motion rules.

## Decisions for this version

1. Translate the two Status examples and their copied entry points.
   Use size names. Pair each color with text and expose each state
   once to assistive technology. Apply both motion preferences to
   the pulse where the example opts in.
2. Give Spinner and Loading visible, translated captions and space
   for rotation. Use the current single feature per example and
   keep the motion fallback local to copied code for 0.11.0.

Keep the existing component APIs and CLI templates. Revisit shared
styles if the isolated local installs below fail with just the
component defaults. Remove the compatibility rules once the minimum
published version passes the same motion checks without them.

## Acceptance

Run `npm run verify` and the Pages navigation suite. Check the live
examples and `npm run verify:example-installs -- --run status_presence
status_sizes spinner_sizes loading_variants`, then repeat with `--copy`.
Check both published installation modes under strict CSP. Verify
normal animation, each stop condition and recovery, accessible names,
both directions and text up to 200%. Compare full and scoped CSS
against source installs.

## Status

The old page failed the language check. In Chinese, the first
named dot still read “API healthy”. Its name had no visible text.
The five service states now use decorative dots. The three named
dots have matching visible captions with `aria-hidden="true"` on
the duplicate text. The size row uses names and checks the ratio
of each diameter to the root font size.

At 320 px in Chrome and WebKit the pulse count was 1, 0, 1, 0, 1
as the preview switched motion off and back on, then the browser
requested reduced motion and returned to normal. Both languages
passed at 100% and 200%. The crate and template only needed a
clarification of the default spacing in their size documentation.

## Spinner and Loading

The old Spinner example failed the visible “Loading” check. Loading
only named the shape. Each Spinner now shows its task and size.
Each Loading variant shows its shape and includes the task in the
accessible name. The captions stay outside the animated elements.
The three columns collapse to one when less than 16 rem is available.

Each browser passed 384 layouts over all four examples at 320, 375,
480, 640, 767, 768, 1024 and 1366 px with 100%, 150% and 200% root
fonts in both directions and both languages. Sampling the animated
examples at five points in a cycle gave 1,536 measurements per
browser including the static service list. The indicators fit without
overlapping the captions. Chromium also passed text contrast and axe
checks on all three routes in 33 presets in each language.

## Styles

At 206 and 700 px in both directions, full, scoped and source scans
produced the same computed styles and dimensions with forced colors
on and off. Removing the matching component file from each scoped
scan broke all four examples.

For the scoped and copied styles, repeat the motion checks at
206 px with double text. In 32 cases per browser the labels and
accessibility tree stayed the same when motion stopped. The
indicators and captions kept their layout positions and dimensions.

| Example | Full CSS | Scoped CSS | Copied CSS |
| --- | ---: | ---: | ---: |
| Service health | 19,336 | 3,194 | 2,844 |
| Status sizes | 19,353 | 3,476 | 3,244 |
| Spinner sizes | 19,431 | 3,804 | 3,576 |
| Loading variants | 19,438 | 4,142 | 3,919 |

Sizes are bytes at gzip level 9. The optimized site's JS, Wasm and
CSS together grew from 1,787,361 to 1,790,276 bytes. Site CSS grew
from 45,613 to 45,667 bytes.

## Delivery

All six English and Chinese guide snippets compiled for Wasm with
one feature each in local and published 0.11.0 crate and source
installs. The four full examples also passed native compilation.
The site build reported dx 0.7.12 with Dioxus 0.7.10. Native
WebViews and screen readers were not tested.

Copy the four examples in each language and each install mode.
All 16 apps built with published 0.11.0 passed in Chromium 149
and WebKit 26.5 under strict CSP. Removing the two wrapper rules
left three Spinner animations and ten Loading animations running
under either stop condition. Restoring the rules stopped them.
The development site still stopped both sets without the fallback.

The local crate and source installs passed the clipboard and strict
CSP checks. The optimized Pages build passed `npm run verify:site-pages`
and `npm run verify:site -- --artifact <pages> --webkit-search`
across 117 routes and 182 examples. Both languages fit at 320 and
375 px. The full suite also covered 33 presets on nine pages.
