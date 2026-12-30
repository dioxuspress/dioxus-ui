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

## Composition

On the old build, `checkBadgeComposition` failed on eight points
of the Rust button. Put the preview inside a form and prevent
submission while counting submit events. Enter and Space on
Inbox each fired one event in each language and left `9+` in
place. Both engines reproduced this.

The entire tag now removes it. At 320 px and normal text,
Remove Dioxus 0.7 measures 93 by 48 px in Touch and 93 by
24 px in Default and Compact. Each action uses `type="button"`.
Inbox now clears and restores the count with zero form submissions.
Switching languages preserves the remaining tags and read state.

Use the same eight widths as the static labels, both languages
and directions, all three densities and 100% and 200% text.
Each engine passed 192 layouts. In Touch each passed 3,456
hit points and 384 simulated taps, including reset. At 320 px
Tab through all three tags and delete them in reverse order.
Check all nine points on the focused control before scrolling.
Use Alt+Tab for WebKit on macOS. All focused targets were visible.

Try every nonempty removal order, including partial sequences,
then reset. In each language and text size the 15 sequences
restored focus to the first previously missing tag. Both engines
passed 132 removals and 60 resets each.

Repeat the [style comparison](#static-labels) in Chinese with
all tags and after removing one and marking the messages read.
The full, scoped and source scans match at 19,330, 5,514 and
5,439 bytes of CSS respectively. Omitting `badge.rs` removes
the status tints. The recipe needs only Badge and Button.

## Delivery

All three examples passed local native checks, Wasm checks and
the two install modes. Check the English and Chinese clipboard
recipes with the published 0.11.0 crate and CLI in 12 separate
apps. All passed in Chromium 149 and WebKit 26.5 under strict
CSP. The English page passed contrast and axe checks under
all 33 presets. Repeat in Chinese after clearing the unread
count and removing the middle tag. Hover Rust and Reset tags
to check their contrast. All 33 presets passed in Chromium.

At gzip level 9 the site's optimized JS, CSS and Wasm grew
from 1,767,271 to 1,772,346 bytes. CSS fell from 45,479 to
45,469 bytes. No library defaults or dependencies changed.
Native WebViews and screen readers were not exercised.

The optimized build passed `npm run verify:site-pages`. The
first `npm run verify:site -- --navigation --webkit-search`
on that artifact stopped at the Menubar grid's single-line
check at 200% text. The same command passed on rerun with no
changes to the artifact or assertion. All 117 routes fit in
both languages at 320 and 375 px. The Menubar issue did not
recur in isolation on either build. In 12 additional trials
on this build the widest name took 82.69 px of an 86 px column
both immediately and two frames later. The cause is unknown.
