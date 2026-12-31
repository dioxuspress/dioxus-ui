# RFC 0155: Marker and Indicator reflow

- Baseline: `76922349`, Dioxus 0.7.10 and published 0.11.0
- Work: [M300](../../TODOs.md#m300-marker-and-indicator-reflow)

## Evidence

On optimized Pages open `/components/marker?lang=en` and
`/components/indicator?lang=en`. At 1366 px and normal text
both examples pass `previewTextOverflow`. At 320 by 560 px
the New label already crosses the preview edge. Double the
root font size. Chrome 159 and WebKit 26.5 both give the
Marker sentences 110 and 108 px for 334 and 198 px of text.
The Today separator fits. The New label extends 9 px beyond
the 206 px preview and the badge extends about 26 px. The
count reaches above the preview. The same failures occur in RTL.

At normal text, test the point 4 px inside the Inbox button's
top end corner. The count receives the hit. The button has
no handler. Neither example changes its content in Chinese.

## Decisions for this version

1. Let the two Marker sentences wrap. When space is tight, put
   the decorative icon above the text. Keep the separator rules
   and short date centered. Use the site's existing language
   option for the rendered and copied example.
2. Leave room for all three Indicator items using logical margins
   and center the items on their corners. Let hits through the
   decorative count. Make Inbox mark the three messages read and
   restore the count on the next activation. Keep the button
   mounted and preserve the local state across language changes.

In a browser experiment both layouts fit after these spacing
changes. MarkerContent deliberately truncates by default and
IndicatorItem can host interactive content. Keep those contracts
and the current feature lists. Revisit shared styling if the
same checks fail with these overrides in a standalone install.

## Acceptance

Extend `npm run verify:site -- --navigation` and
`npm run verify:example-installs -- --run marker_variants indicator_counts`.
Repeat with `--copy`. Check both languages, normal and double
text, narrow and wide columns and both directions. Measure
each badge against the preview and its anchor. Check Enter,
Space, the overlapping touch area and the accessible count.
Compare the recipes against published 0.11.0.

## Marker results

The new `checkMarker` failed on both sentences in both directions
at double text on the old build. The wide control passed. The
example now allows wrapping and switches to a centered column
below 10 em. The Today separator keeps both rules. Existing
applications can opt in with `class: "whitespace-normal wrap-anywhere"`
on `MarkerContent`. No changes to the component are needed.

At 320, 375, 420, 480, 640, 767, 768, 1024 and 1366 px, test
100%, 150% and 200% text in both languages and directions.
Chrome 159 and WebKit 26.5 each passed 108 layouts. Replacing
the first message with 72 consecutive letters also fit. The
English page passed contrast and axe checks in all 33 presets.

Run `npm run verify:example-installs -- --run marker_variants` and
repeat with `--copy`. Both local installs checked the English
and Chinese clipboard entries. The Chinese apps passed in
Chromium 149 and WebKit 26.5 under strict CSP.

Compare the computed styles for the Chinese example in 206 and
700 px columns in both directions with forced colors on and off.
The full crate scan, scoped scan and source copy matched at
19,367, 3,619 and 3,306 bytes of CSS respectively at gzip level 9.
Removing `marker.rs` from the scoped scan lost the flex layout
and muted fill. The only component copied was Marker.

## Indicator results

The old Pages build failed `checkIndicator` in both engines.
At normal desktop size, the inline badges were offset from the
corners and the count intercepted the top corner of the button.
At 320 px the labels also failed in both directions.

The demo uses flex layout on each item to remove the extra
line height around the badge. Only the duplicate count ignores
pointer input. The label on Inbox includes the current count
and action. The native button toggles the local state without
submitting an enclosing form. The avatar still has a named
presence dot. The tile uses a span inside the inline wrapper.

The first revision passed the text and corner checks, which
allow one pixel for rounding. But in a 206 px installation
column with 200% text, the 160 px tile and 48 px start margin
needed 208 px. Centering them left one extra pixel on each
side. Comparing the row's scroll and client widths exactly
caught this in both browsers. The 4.5 rem tile leaves 14 px
to spare at this size.

At 320, 375, 480, 640, 767, 768, 1024 and 1366 px, check both
languages, both directions, all three densities and normal and
double text. Chrome 159 and WebKit 26.5 each passed 192 layouts.
In Touch each passed 576 points from `hitGrid` and 128 taps.
Tap 4 px inside the top end of Inbox under the count to mark
all read, then tap the center to restore it.

For all 33 presets at 320 px, sample the overlap every 2 px.
Keep points that hit Inbox with the count hidden. Check the
same points with it visible. This excludes the area outside
rounded button corners. All 6,983 points in Chrome and 6,975
in WebKit still reached the button.

Run `npm run verify:example-installs -- --run indicator_counts`
and repeat with `--copy`. Both local modes checked the English
and Chinese clipboard and ran the Chinese app in Chromium 149.
The same apps passed in WebKit 26.5. Both examples also passed
native checks, source copy Wasm checks and `dxui doctor`.

Repeat the [style comparison](#marker-results) with the count
present and absent. The three scans match at 19,350, 5,979 and
5,830 bytes of CSS at gzip level 9. Omitting `indicator.rs`
breaks placement and increases the row's scroll width. The
example still uses only Indicator, Avatar, Badge, Button and
Status. The optimized site JS, CSS and Wasm together grew from
1,765,221 to 1,767,271 bytes at gzip level 9 across both tasks.
The site's CSS accounts for 21 bytes of that increase.

## Compatibility and site checks

Copy the English and Chinese examples into separate applications
using the published 0.11.0 crate and CLI. Give each package a
distinct name so the shared build cache cannot reuse an older
demo. All eight apps passed in Chromium 149 and WebKit 26.5
under strict CSP. With Inbox inside a form, Enter and Space
caused zero submissions in either language in Chrome and WebKit.

The optimized build passed `npm run verify:site-pages` and
`npm run verify:site -- --navigation --webkit-search` with the
prepared artifact. All 117 routes fit at 320 and 375 px in
English and Chinese. Both component pages passed contrast and
axe checks under all 33 presets in Chromium. Native WebViews
and screen readers were not exercised.
