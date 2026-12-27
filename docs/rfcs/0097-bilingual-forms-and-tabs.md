# RFC 0097: Bilingual Forms and Tabs

- Baseline: `08c69f32`, Dioxus 0.7.10, published consumers on 0.11.0
- Work: [M242](../../TODOs.md#m242-bilingual-forms-and-tabs)

## Findings

On the optimized M241 site, submitting `abcd` leaves an error while
`测试字符` produces a receipt. Both have four characters. The form checks
UTF-8 byte length twice. The neighboring counter uses Rust `char` values.

On the same Chromium build, `@a.b` and `a@b.c@d` fail native email
validation but the demo marks both ready for verification. The default
`ada@dioxuspress` passes the browser check and fails the demo's dotted
domain rule. All eight previews keep English labels in Chinese. The
repository tabs describe 100 components and a latest release of 0.7.0.

## Design for this version

Keep each example self-contained with the optional language prop from
[RFC 0095](0095-bilingual-overlay-examples.md). Translate labels,
placeholders, status text and accessible names. Keep identifiers and
drafts stable. Localize a preset when the reader chooses it. Preserve
its text on later language changes. Show a local receipt and retain the
existing motion controls. Count Unicode scalar values after trimming
the feedback. Combining marks can count separately. The 140-character
counter still includes every character typed.

Use `type="email"` and a native `pattern` for the demo's dotted domain
policy. Read the input's `ValidityState` from the bubbling event.
In 0.7.10 the public `FormData::valid()` tests only whether the value
is nonempty. It bypasses the Web renderer's validation method. The
existing Web tree includes `web-sys` and `wasm-bindgen`. Declare them
directly for this WASM example and limit the extra binding to this
recipe. Keep the hint neutral without a Web event. Leave an empty optional
field neutral. A format check cannot establish mailbox ownership.
Revisit event forwarding only if either published Web install fails
`npm run verify:example-installs -- --run input_validation` or the same
command with `--copy` due to missing events.

Keep tab values independent of translated labels. Use a fictional project
with consistent issues and release notes. Show the actual example markup
in the Code panel. Keep tab groups independent. Use existing components
and the published component feature lists. Keep Web event handling in
the example. No change to the library or CLI is needed if the checks pass.

## Acceptance

1. Verify trimmed ASCII, Chinese, mixed text and emoji at 11 and 12
   characters. Check the counter limit, presets, clear, resubmission,
   status and motion across languages.
2. Exercise native email validity, hints and accessibility state together.
   Toggle a sample key by keyboard and preserve edited values.
3. Check horizontal and vertical keyboard navigation at 320 px, disabled
   items, independent panels, retained edits and stable element links.
   Run both installation modes for the eight examples, check published
   Web recipes, run workspace and optimized Pages checks under strict CSP,
   and record the measured cost and test limits.

## Textarea results

Four Chinese characters now fail the minimum. The form keeps the raw
draft on failure and displays the trimmed text on success. A second
empty submission removes the old receipt. Editing either of the two
auxiliary textareas used to lose the draft when its placeholder changed.
Both now bind the draft and the language switch test verifies the values.

The 320 px check exercises the 11/12 and 140/141 boundaries, all three
Chinese presets, a long unbroken receipt and the English reset. Chromium
passed the supplementary character `𠮷` and the existing fade and motion
opt-out checks. On this Mac, Chromium 149 headless also crashed on a
plain HTML textarea containing U+1F600. WebKit passed the same boundary
and interaction tests using that emoji.

## Input results

The original Web demo returned `aria-invalid="false"` for `@a.b`.
With the field's native check, six invalid addresses, a plus tag on a
subdomain, and clearing the field all agreed with the hint in Chromium
and WebKit at 320 px. The key reveal control retains focus and describes
its target. Switching languages preserves the visible key, search,
document title and work address.

The site already built `web-sys` 0.3.106 and `wasm-bindgen` 0.2.129.
The only lockfile change adds the site's direct edge to `web-sys`.
The Input feature and the other seven examples keep their dependencies.
