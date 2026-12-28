# RFC 0119: Steps

- Baseline `6f7cf914` with Dioxus 0.7.10 and Web installs on 0.11.0
- Work tracked in [M264](../../TODOs.md#m264-steps)

## Reproduction

At 320 px in Chrome 159 and WebKit 26.5, set the root font size
to 200%. Checkout, milestones and onboarding need 484, 277 and
476 px in a 206 px column. The document grows to 541 px. At 100%
it fits, but switching to Touch leaves Workspace 24 px tall while
Continue grows to 48 px. Hit testing 21 px above and below the
center of Workspace misses both times. Switching the site to Chinese
leaves the step names and the completion text in English.

Wrapping long words alone still leaves two overflowing previews.
Wrapping the actions and stacking the steps fixes the width in both
browsers. Keep a horizontal example to exercise that layout too.

## Plan

1. Let labels wrap inside their own columns. Keep the vertical track
   intact and follow the reading direction. Limit horizontal circles
   to their share of the track. Let a complete step announce its
   status in Chinese using the existing HTML language attribute.
   Preserve current, upcoming, English and custom class behavior.
   Check SSR, template parity, isolated installs and generated CSS.
2. Keep checkout horizontal. In the narrowest columns show the
   current name below the numbers and keep every name available
   to assistive technology. Stack the detailed milestones and
   onboarding actions. Put native keyboard and touch targets on
   the stage names. Use the same state for both languages and
   announce changes made with Back and Next.

Use a single ordered list per process so resizing keeps focus and
does not duplicate the current step. Use the theme's progress line,
outlined current number and quieter future steps. Preserve the
existing Button and Badge imports per example. No new runtime or
observer is needed for these layouts. Revisit the compact layout
if `npm run verify:site -- --webkit-search` fails the preview width,
circle separation or hit tests at either text size.

## Checks

Measure each list and preview as well as the document. Check both
directions, both languages, normal and double text, keyboard navigation,
disabled boundaries and Touch. Test the copied code in both install
modes under strict CSP, including the published 0.11.0 versions.
Repeat the optimized site survey and record any remaining overflow.

## Isolated component

Render a four-step list in both orientations with only `steps`
enabled. Use one long unbroken word, one Chinese completion and
a current step. Measure at 206, 262 and 600 px, at 16 and 32 px
root size, in both directions. At the narrowest size, limiting
width alone gave a 41 by 44 px oval because the line box plus
borders exceeded the circle. Single line height on the number
kept it square in Chrome 159 and WebKit 26.5. The vertical
indicators kept their full two rem width.

For the same SSR app, `dxui init --crate --scoped` included only
`density.rs` and `steps.rs`. Minified Tailwind CSS at gzip level 9
fell from 16,651 to 4,239 bytes. Computed styles matched the full
scan on all 36 elements on both default and raised surfaces.

## Examples

Keep the four numbered checkout positions on screen. Below 20 em,
move the current name under the row and visually hide the labels
inside their list items. A status region announces the name in
either layout. At the first or last step, native disabling caused
the focused action to lose focus. Mark the boundary with
`aria-disabled` and check the current index before changing it.

The first version fit the preview but wrapped the last letter of
Workspace at 320 px. A negative margin and a percentage width
shortened the button. Keep the label flush with the start edge and
measure the rendered text against one line in both languages.

| Example | Features | Full scan | Scoped scan | Elements |
| --- | --- | ---: | ---: | ---: |
| Checkout | `steps`, `button` | 16,897 | 5,984 | 86 |
| Milestones | `steps`, `badge` | 16,770 | 5,064 | 46 |
| Onboarding | `steps`, `button` | 16,897 | 6,071 | 50 |

Each standalone app above renders English and Chinese. Sizes are
minified CSS bytes at gzip level 9. Both scans produced matching
computed styles on the sampled elements. The optimized site CSS,
JS and WASM total grew from 1,637,600 to 1,642,433 bytes compressed.

In Chrome 159 and WebKit 26.5 all three examples fit the 206 px
column at double text size. Of 102 pages per language, only Steps
changed width, from 541 to 320 px. Each browser passed 96 layouts,
2,016 hit tests and 96 simulated taps. The tests cover four widths,
two languages, both directions, three densities and two text sizes.
Chromium passed 18 axe scans and 216 theme layouts. Physical
devices, native WebViews, Firefox and screen readers were not tested.

The site and current generated module read the language on each step.
The 0.11.0 crate and CLI accept the same examples, but their hidden
completion suffix remains English. The examples set explicit circle
sizes and logical alignment for these older stylesheets. A source
copy can pick up the new suffix by refreshing `steps.rs` and rebuilding
Tailwind.
