# RFC 0158: Alert examples and keyboard focus

- Baseline: `96820437`, Dioxus 0.7.10 and published 0.11.0
- Work: [M303](../../TODOs.md#m303-alert-examples-and-keyboard-focus)

## Evidence

Open `/components/alert?lang=en` at 320 by 560 px, select Touch
and increase text to 200%. Wrap the action preview in a form
and count prevented submits. In Chrome 159 and WebKit 26.5
all three controls pass nine hit points. Enter on Retry queues
one attempt and submits the form. Dismiss and Show update notice
both leave focus on the document body. Switching to Chinese
leaves all nine messages and the retry feedback in English.

At normal size the titles pass `previewTextOverflow`. At 150%
and 200% Chrome reports 2 and 3 px of vertical overflow on all
nine titles. The text stays inside the alert padding. WebKit
reports no scroll overflow, but the text range extends 2.84 px
below the line box at 200%. A line height of 1.25 contains the
ranges in both engines at all three sizes.

## Decisions for this version

1. Localize Variants and Status, mark their language in the
   copied examples and give wrapping titles more leading.
   Keep the semantic surfaces and the Alert-only install.
2. Give the actions the same title treatment. Make each button
   safe in a form. Preserve keyboard focus through dismissal
   and restoration without moving focus on first render. Retry
   twice, dismiss, change languages and restore the notice.
   The second attempt must still be visible.

Use `AlertTitle`'s existing class override so the examples work
on 0.11.0. The measured ranges leave space before the description
and no clipping was observed on the default surface. Revisit
the shared default if the default title overlaps its description
or escapes the alert at 320 px and double text. Keep the action
state in the example. A passive alert has no focus target.

## Acceptance

Run `npm run verify:site -- --navigation` and
`npm run verify:example-installs -- --run alert_variants alert_status alert_actions`.
Repeat the install checks with `--copy`. Check narrow and wide
layouts, both directions, both languages, touch and keyboard.
Run the copied recipes with the published crate and CLI under
strict CSP. Only the actions example should require Button.

## Variants and status

The old preview failed the language assertion in `checkAlertMessages`.
Both examples now set `lang` and use the selected language in their
copied entry points. The first layout passed the overflow check but
left the final letter of “maintenance” alone on a line at 320 px and
double text. The shorter “Service update” title fits on two lines.
Balanced wrapping also keeps the English invoice number together.

For each example, check 320, 375, 480, 640, 767, 768, 1024 and
1366 px in both directions and languages at 100%, 150% and 200%
text. Chrome 159 and WebKit 26.5 each passed all 96 layouts per
example. Title ranges stayed inside the alert, above the description.

Both recipes require only Alert. In Chromium at 206 and 700 px,
the full, scoped and source-copy scans produced the same computed
styles in both directions with forced colors on and off. Gzip level
9 sizes were 19,388, 3,742 and 3,500 bytes respectively. Removing
`alert.rs` from the scoped scan lost the surface colors.

## Action targets

At 320 px, normal text and Touch density, Retry is 51.36 by 48 px.
In 24 of 33 presets its 14 px radius cuts off two points in Chrome
and one in WebKit. The default theme passes. With a 56 px minimum
width both engines pass all 33 presets. Use more inline padding
on these short buttons and test the targets during the preset scan.

The new preset check failed on both lower corners of Retry in
the acid theme before the change. The English button now measures
67.36 by 48 px. The English and Chinese controls passed all nine
points in all 33 presets in both engines, with the notice visible
and dismissed. Chromium also passed contrast and axe checks for
all 33 presets in each language.

## Keyboard and touch

The toggle renders in either the notice or the space it vacated.
Set a focus request on activation and consume it when the new
button mounts. Opening the page does not move focus. Enter and
Space queue separate retries. Dismissing the notice, changing
language and restoring it preserves the count and translates
the feedback. No action submits an enclosing form.

At 1366 px with normal text and 320 px with double text, each
engine passed 64 focus checks across both directions and languages.
Tab and Shift+Tab reach Retry and return to the current toggle.
On macOS, WebKit uses Alt+Tab. Measure the target without scrolling
it into view after each focus change.

Repeat the static layout matrix at all three densities. Wait two
frames after programmatic scrolling before sampling tap coordinates.
An immediate sample was stale by 41 px after a direction change.
Chrome and WebKit each passed 288 layouts, 2,592 Touch hit points
and 288 simulated taps, with 96 retries and zero submissions.

Only Button accompanies Alert. The full, scoped and source-copy
styles matched before and after dismissal, at 19,407, 5,615 and
5,546 gzip bytes respectively. Removing Alert from the scoped scan
lost the tinted background.

## Delivery

All three examples passed native checks and both local install
modes. The first clipboard run during concurrent debug builds
found two copies of the Getting Started guide. A separate run
passed with the original strict locator. Using the published
0.11.0 crate and CLI, the 12 apps from the English and Chinese
clipboard recipes ran under strict CSP in Chromium 149 and
WebKit 26.5. Native WebViews and screen readers were not tested.

The optimized build passed `npm run verify:site-pages` and
`npm run verify:site -- --navigation --webkit-search`. All 117
routes fit at 320 and 375 px in both languages. At gzip level 9,
JS, CSS and Wasm together grew from 1,776,558 to 1,780,091 bytes.
CSS stayed at 45,558 bytes. The library and templates are unchanged.
