# RFC 0171: Direction example

- Baseline `217cbf08`, Dioxus 0.7.10 and published 0.11.0
- Work in [M316](../../TODOs.md#m316-direction-example)

## Evidence

Open `/components/direction?lang=en` at 320 by 560 px with double
text. Switch to Chinese. The toggle and instructions stay in
English. The instructions take 320 px of height and describe
arrow keys, but the preview has no items to navigate.
Neither language guide includes a Rust example.

In Chrome 159 and WebKit 26.5, start on the middle of three
native radios inside a wrapper with `dir="rtl"`. ArrowLeft goes
to the third item in Chrome and the first in WebKit. The same
experiment with a native range also gives different results.
The library's horizontal Radio Group goes to the third item
in both browsers. The account Tabs example follows the inner
direction across RTL, LTR and RTL changes under an RTL parent.
It skips the disabled item, wraps and honors Home and End.

## Decisions for this version

1. Show how to scope direction with `direction` alone. Include
   a nested override, explain the default wrapper and distinguish
   text direction from language. Compile both guides with the
   workspace and 0.11.0 crate and source copy.
2. Replace the preview's `toggle` dependency with `tabs`. A native
   button changes the reading direction of a numbered itinerary.
   Keep the controls and help outside that scope. Use stable
   values to retain the selected stop when direction or language
   changes. Show the next key and make focus and selection visible
   with forced colors. Keep the stops on one row with double text.

The [existing keyboard script](0025-right-to-left-arrow-mirroring.md)
already reads computed direction on every key press. Keep the
Direction API and its install independent of Tabs. Revisit the
script if the runtime RTL cases fail under
`npm run verify:runtime-interactions -- --csp`.

## Acceptance

Fail the guide build on the missing examples and the browser check
on the old preview. Check order, focus, selection, wraparound, panel
links, language changes, narrow screens, touch and presets. Run
`npm run verify:example-installs -- --run direction_rtl` and its
`--copy` variant. Compare scoped and copied CSS to the full scan,
check strict CSP, published installs and the optimized Pages build.
