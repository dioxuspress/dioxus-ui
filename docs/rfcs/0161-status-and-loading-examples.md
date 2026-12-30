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
