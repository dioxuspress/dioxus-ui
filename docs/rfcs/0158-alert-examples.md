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
