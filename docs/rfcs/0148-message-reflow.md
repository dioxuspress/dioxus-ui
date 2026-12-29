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
