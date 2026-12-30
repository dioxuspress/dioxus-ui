# RFC 0156: Badge labels and removable tags

- Baseline: `9f74ed3a`, Dioxus 0.7.10 and published 0.11.0
- Work: [M301](../../TODOs.md#m301-badge-labels-and-removable-tags)

## Evidence

Open `/components/badge?lang=en` on optimized Pages at 320 by
560 px. Choose Touch in the composition example. In Chrome 159
and WebKit 26.5, `hitGrid` reaches Inbox at all nine points.
It reaches the 16 px square Remove Dioxus 0.7 button only at
its center. Press Enter there. Focus returns to the page body.
Reset tags appears only after all three removals. Inbox has
no handler and would submit an enclosing form.

At 320 and 1366 px all three previews pass `previewTextOverflow`
at normal and double text in both directions. Switch to Chinese.
All three previews still use English, including the button names.

## Decisions for this version

1. Use the existing language prop for the variants and status
   examples, including their installation recipes. Keep the four
   size codes. Check the labels and bounds in both languages.
2. Make the whole removable tag a single named button with a
   visible cross. Use the existing Button density and focus styles.
   After removal, focus the next tag, the previous tag at the
   end, or Reset tags when empty. Offer reset after any removal.
   Focus the first restored tag. Keep the order and state across
   language changes. Make Inbox clear and restore its unread count
   without submitting a form.

The interactive controls belong to this example. Badge itself
renders a span and the static labels fit. Keep Badge and its
template unchanged. Revisit the component if the static bounds
checks fail with the published crate or copied source.

## Acceptance

Run `npm run verify:site -- --navigation` and
`npm run verify:example-installs -- --run badge_variants badge_status badge_composition`.
Repeat the installs with `--copy`. Check narrow and wide layouts,
both directions, normal and double text, Enter, Space and Touch.
Compare the installs with published 0.11.0 and check contrast
across all presets. No new features or browser scripts are needed.

## Static labels

The new `checkBadgeLabels` passed both English previews on the
old build in Chrome and WebKit. Both Chinese checks failed.
The examples now use `zh` and set `lang` on their root elements
so the standalone apps also declare the language of the labels.

At 320, 375, 480, 640, 767, 768, 1024 and 1366 px check both
languages and directions with 100%, 150% and 200% text. Both
engines passed 192 layouts across the two examples.

Compare computed styles in 206 and 700 px columns with forced
colors on and off and both text directions. Full, scoped and
source copy CSS give matching results. For variants the CSS
sizes are 19,320, 3,810 and 3,566 bytes at gzip level 9. For
status they are 19,320, 3,795 and 3,551 bytes. Removing
`badge.rs` from the scoped scan breaks both layouts. Neither
source install includes Button.
