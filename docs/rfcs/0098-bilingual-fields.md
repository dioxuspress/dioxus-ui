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
