# RFC 0148: Message and Bubble reflow

- Baseline: `52217452`, Dioxus 0.7.10, published consumers on 0.11.0
- Work: [M293](../../TODOs.md#m293-message-and-bubble-reflow)

## Reproduction

Open the [thread and standalone bubbles](../roadmap.md#next-candidate-for-m293)
in a 206 px preview at 200% text. The avatar and gap take 88 px.
The first bubble needs 125 px and gets 118 px. Replace its text
with 72 lowercase x characters. The overflow grows from 7 to 902 px.
The same text in a standalone outlined bubble exceeds its frame
by 816 px in Chrome. Normal sentences fit in that bubble.

## Layout

Give the content a 10 rem flex basis. Keep the current avatar
size and let the row wrap when avatar, gap and basis do not fit.
Allow the content to shrink on its own line. Keep the avatar at
the main start of the reversed row. Just wrapping moved it 142 px
to the [wrong edge](0147-navigation-reflow.md#preview-survey).
Wrap long identifiers, header and footer items and reactions.
Preserve compact short bubbles and caller class overrides.

Keep `message` and `bubble` independently installable. The Chat
block already uses both and omits an avatar for outgoing rows.
Keep the existing props, DOM order and app-owned semantics. Leave
explicitly sized media and code scrolling to the consumer.

## Site and acceptance

Use a short design review conversation in English and Chinese.
Keep time, sender, read state and delivery failure visible. Show
all seven surfaces and reactions at both edges and the center.
Use the current theme tokens and text scale. Keep copied examples
usable with the 0.11.0 crate and CLI.

Check both directions at 100% and 200% text with and without an
avatar, including wide layouts. Check text bounds inside surfaces,
metadata and reactions, including an unbroken identifier. Compare
both browsers, isolated installs, scoped CSS and the full preview
survey. Keep site probes out of the component runtime.

## Component checks

Run `cargo test -p dioxus-shadcn --no-default-features --features message,bubble --lib -- message::tests bubble::tests`.
Four tests failed on the baseline and all ten passed after the
change. The old `flex-1` and explicit no-wrap utilities still
override the corresponding defaults. Template parity passed.
`npm run verify:example-installs -- --copy message bubble message_thread bubble_chat bubble_reactions chat`
checked three examples and three roots on native and Wasm.

Before changing the demos, build optimized Pages and set each
preview to 206, 320 and 512 px at 100% and 200% text. Repeat
with `dir="ltr"` and `dir="rtl"`, then remove the avatars.
Measure the corresponding avatar and bubble edges against their
parents, allowing one pixel for rounding. At 206 px and double
text, the two surface heights went from 320 and 224 px to 176
and 128 px. The avatar stayed at its edge. At 512 px neither
row stacked. Without an avatar both bodies filled the row.

In Chrome 159 and WebKit 26.5, replace each surface and metadata
label in turn with a 72-character identifier. For metadata and
reactions also try four sibling spans, ending with the identifier.
Check scroll widths and the line rectangles from a DOM Range.
Both engines kept the text inside the boxes and the preview.
Top and bottom reactions stayed on the requested side.

Check each feature separately with `cargo check -p dioxus-shadcn --no-default-features --features message`
and repeat with `bubble`. Both compile. Both report an unused
`dioxus-shadcn-primitives` dependency. On native and Wasm,
`cargo tree` confirms this direct dependency. Keep the manifest
decision and the build cost test from [RFC 0117](0117-tree.md#tree-build-cost).
The two features do not enable each other. The thread example
opts into both.
