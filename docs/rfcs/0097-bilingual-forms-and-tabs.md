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
recipe. Keep the hint neutral when the optional field is empty or the
renderer cannot provide browser validity. A format check cannot establish
mailbox ownership. Revisit event forwarding if
`npm run verify:example-installs -- --run input_validation` or the same
command with `--copy` fails due to missing events.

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

## Tabs and narrow layouts

The old repository list occupied two rows in English at 320 px. The new
list keeps the issue count, moves the release information to its panel
and reduces the gap on small screens. The keyboard test exercises all four
lists. Changing the site language preserves the active tabs, panel ID
and both account drafts. The bordered tabs show a real badge alongside
its matching RSX. Shortening the Atlas description also eliminates a
two-character last line in Chinese at this width.

In the optimized build at 320 px, all eight examples fit with Touch
density in both languages across 36 header theme options. All three
horizontal lists stayed on one row in those 576 preview checks.
Chromium passed 36 axe and text contrast checks after interaction
across light and dark themes at 320, 375 and 1366 px. WebKit passed
the three bilingual interaction checks. These are macOS browser
results. Physical phones and native WebViews were not tested.

## Site cost and installation

The [catalog comparison](../roadmap.md#bilingual-overlay-examples)
went from 128 to 121 previews with matching Latin strings. All eight
changed their visible text. The Input states example retains `you@example.com`
and `dioxus-press` as sample identifiers in both languages.

The optimized entry references 1,449,707 bytes of WASM, 23,530 bytes
of JavaScript and 39,648 bytes of CSS at gzip level 9. The total of
1,512,885 bytes is 10,845 bytes above M241 for the whole site. The
library, CLI templates and component feature graph are unchanged.

Both modes of `npm run verify:example-installs -- --clipboard` checked
all eight examples in isolation in English and Chinese. The two live
email installs also passed `--run input_validation` under strict CSP.
Following the [published version check](0095-bilingual-overlay-examples.md#published-version-check),
all 16 Web projects compiled with the 0.11.0 crate or generated source.
The published email and feedback apps passed input validation at 320 px
under strict CSP in both modes. All six published Tabs apps passed
keyboard checks at the same width, including the independent badge
preview, the vertical list and the disabled account item. In the other
six apps we checked the title draft, reveal button, disabled fields
and 140/141 counter boundary. All 16 apps ran under strict CSP.
