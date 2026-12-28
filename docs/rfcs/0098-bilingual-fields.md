# RFC 0098: Bilingual Fields

- Baseline: `b45c9739`, Dioxus 0.7.10, published consumers on 0.11.0
- Work: [M243](../../TODOs.md#m243-bilingual-fields)

## Reproduction

In the optimized M242 site at 320 px, three spaces pass Field's
three-character username check. Label activates the notification switch.
In Validator, `invalid-email` fails native validation while the input
reports `aria-invalid="false"` with no description. Replacing it with
`ada@example.org` leaves the error visible. In InputGroup, pressing Enter
on Clear leaves focus on the document body.

Clicking the InputOtp label leaves focus outside the input. The example
occupies 262 px in the default density. In Touch the six slots need
311 px and the last one extends beyond the transparent input. Its right
edge is at 340 px. The actual input stays at 262 by 44 px.

## Decisions for this version

1. Use the existing bilingual entry convention. Keep IDs, switch state and
   raw edits stable. Count Unicode scalar values in the trimmed username.
   Test the error description both when it appears and when it disappears.
2. Keep a read-only sample of a correctly formatted package name, with no
   registry lookup. Let readers correct the optional email. Use the native
   email rule without the extra dotted-domain policy in the Input demo.
   Link each hint to its input. Derive the wrapper, hint and input state
   from the same result. Use the Web event binding described in
   [RFC 0097](0097-bilingual-forms-and-tabs.md#design-for-this-version)
   only in the Web recipe. An empty field or missing renderer result is
   neutral. Keep validation policy in the app.
3. Use the mounted search input to restore focus after clearing. Let the
   reader correct the reserved handle. Connect the OTP label to its
   native input and describe progress. Size the six presentation slots
   to fit the preview while keeping the single Touch input at least
   44 px high. Keep digit filtering and autofill on that input.

## Acceptance

Run `npm run verify:site` at 320 px with keyboard, edits in both
languages, Touch density and slot geometry checks. Run both modes of
`npm run verify:example-installs -- --clipboard` for these five examples
and check the published Web recipes under strict CSP. Revisit the
component boundary if the published API cannot pass the same focus,
validation or hit area checks. Run the workspace gates and optimized
Pages checks and report the cost and the platforms tested.

## Results

The username error now persists for ASCII spaces, a padded two-letter
name and two Han characters with full-width padding. A three-character
name clears the error without trimming the edit. The labels focus the
text field and activate the switch in either language.

The email example now sets the control's `aria-invalid` and the state of
both validator parts together. In Chromium and WebKit, correcting the
address removes the alert and clearing the input gives a neutral hint.
`ada@local` passes the browser's email rule here. The separate Input
example still requires a dotted domain. The 0.11.0 Validator wrapper
does not expose an `oninput` handler, so the demo reads the bubbling
event on the surrounding grid. Only the email example on this page
needs the Web bindings.

The Clear action returns focus to the search input on keyboard and
pointer activation. A reader can keep typing immediately. The handle
example removes its error and description together. Both languages
preserve website, amount and handle edits.

At 320 px the code group now fits in 262 px across all three densities.
Both groups and their slots can shrink. The Touch input is still 44 px
tall. The WebKit flex layout measured the last edge at 291.015625 px
and the input edge at 291 px. The test compares rounded edges and
clicks two pixels inside the last slot. Both that click and label
activation focus the input. The test preserves a leading zero while
changing languages, filters non-digits, caps the code at six digits
and verifies Backspace and the accessible description.

A separate WebKit touch simulation tapped the last slot, switched
languages with four digits entered and tapped the label. It also
cleared the group search and typed a replacement without another tap.
In Chromium, pasting `0A3-87654` from the clipboard produced `038765`.

## Coverage and cost

All four interaction checks passed in Chromium and WebKit on macOS.
The optimized site passed 360 Touch layout checks at 320 px across
five examples, two languages and 36 theme options. Chromium passed
54 axe and text contrast checks after interaction at 320, 375 and
1366 px in light and dark mode. Physical devices, platform SMS autofill
and native WebViews were not tested.

In the [catalog comparison](../roadmap.md#bilingual-overlay-examples),
the matching Latin string count fell from 121 to 119. All five previews
changed their text. Three retain `you@example.com`, `example.com` or
`Ada Lovelace` as sample data.

The optimized site entry totals 1,521,982 bytes at gzip level 9.
WASM accounts for 1,458,803 bytes, JavaScript 23,533 and CSS 39,646.
The 9,097 byte increase over M242 is specific to the documentation site.
Library code, component features and CLI templates are unchanged.

Both modes of `npm run verify:example-installs -- --clipboard` verified
all five examples in isolation, including English and Chinese entries.
Both `--run validator_states` checks passed. Following the
[published version check](0095-bilingual-overlay-examples.md#published-version-check),
all ten projects compiled for Web and passed interaction checks at
320 px under strict CSP with the published 0.11.0 crate or source copy.
