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

## Reaction alignment

On the first bilingual build a 448 px BubbleGroup stretched
each bubble to the full group width. At 1366 px the center of
“2 agree” missed the center of its 112 px surface by 168 px.
The end of the Chinese timestamp missed the end of the muted
surface by 312 px in Chrome and 313 px in WebKit.

Fit the bubble column to its children and use an auto margin
at the inline start for end alignment. A live DOM trial removed the gap in
both languages and directions at 1366 px and 320 px. This also
works outside BubbleGroup. Use `w-full` to place reactions
relative to a full row. When the reaction is wider than the
surface, the wider child still determines the column width.
Check the visual anchors when the surface is the wider child.

## Example checks

Run `npm run verify:site -- --artifact <pages> --webkit-search`.
The new check toggles the site language and examines each
preview at 1366 and 320 px, at 100% and 200% text. It compares
line rectangles with the preview and the individual text box,
and tests both directions. The first English build failed on
“2 agree” in both directions. The same alignment check caught
the issue in a standalone 0.11.0 app. The corrected optimized
previews passed in Chrome 159 and WebKit 26.5.

All 33 presets passed the contrast and accessibility checks on
both pages in English at desktop width and in Chinese at 320 px
in Chromium. Before the Chat block follow-up the optimized
site grew from 1,734,677 to 1,738,573
gzip bytes for CSS, JS and Wasm together. The stylesheet grew
from 44,790 to 44,796 bytes.

Run `npm run verify:example-installs -- --run bubble_chat bubble_reactions message_thread`
and repeat with `--copy`. For published consumers, use the
manifest, source, install command and entry point copied from
each language, the 0.11.0 CLI and Rust edition 2024. All three
examples use fixed density.

Both local modes and the twelve published apps passed under
strict CSP. Chromium and WebKit checked the published apps at
700 and 206 px, including double text in the narrow host. The
paired Button builds in `npm run verify:delivery` still differ
by 54 gzip bytes with all 102 features enabled. This measures
the JS and Wasm for an app rendering only Button.

The local dx 0.7.12 version check flagged Dioxus 0.7.10 on
each release build. Both completed and the resulting assets
mounted. Touch and IME events were simulated. Native WebViews,
hardware keyboards and screen readers remain untested.

Compile CSS for each Chinese example with the local CLI using
`init --crate`, `init --crate --scoped` and `init --copy` plus
`add`. The computed styles and element sizes matched in LTR and
RTL at 206 and 700 px with normal and forced colors. Removing
the component from the scoped scan changed the measurements.

| CSS at gzip level 9 | Full scan | Scoped | Source copy |
| --- | ---: | ---: | ---: |
| Bubble chat | 19,244 | 3,553 | 3,262 |
| Bubble reactions | 19,244 | 3,585 | 3,290 |
| Message thread | 19,244 | 3,885 | 3,471 |

## Preview survey

Across 102 component pages in each language, the count of
previews with horizontal overflow fell from four to three.
Page widths stayed within the viewport. Check text inside
fixed-height actions separately from preview widths.

In a 320 px viewport at 200% text, measure the actual 206 px
preview and the inner controls separately. The following live
DOM experiments in both browsers on the component build kept
the original site examples. They are starting points for M294.

- Capping the phone notch at 60% of the display removes 9 px
  of Mockup overflow. The app window still hides text. Its
  heading row needs 154 px and has 108 px. Using 5% padding
  and allowing long words to break keeps the text inside.
  The terminal uses its own scroll area by design.
- Set the Radial Progress grid track to `minmax(0,1fr)`, cap
  each ring at 100% width and use automatic height with a
  square aspect ratio. The large ring shrinks from 224 to
  206 px but the preview still overflows by 9 px. Letting
  the control row wrap removes the rest.
- On Typography, `overflow-wrap: anywhere` removes 11 px
  of overflow in Chrome. WebKit goes from 16 px to 8 px.
  Making the inline code an inline block eliminates that
  remainder. Check line breaks around punctuation before
  deciding on a default.

## Chat block follow-up

In the Chat block on the bilingual build, type a draft into the
Message textarea and dispatch a cancelable, bubbling Enter keydown
with `isComposing: true`. Chrome and WebKit both append it to the
transcript and clear the field. The block listens on a wrapper.
The comment predates the keyboard and composition callbacks now
present on Textarea, including in 0.11.0.

At 320 px with double text, Send ends 111 px outside the preview.
The composer needs 342 px and has 206 px. The sample file in the
transcript still overflows by 290 px. The previous build overflowed
by 378 px. The message layout change made more room, but the block
still gives the file an explicit 16 rem width. The same 72-character
message sent from the textarea fits in both writing directions.

Handle Enter directly on Textarea, leave composition keys alone
and preserve Shift+Enter line breaks in the transcript. Test
both the keyboard flag and the composition lifecycle, including
a pending file. Keep the draft and files until an explicit send.
Wrap the composer and fit attachments within the block. The grid
track alone leaves the pending filename with zero width. Check
the text and remove button as well as the scroll widths. Preserve
the wide layout, the nine component dependencies and the app's
`on_send` contract. Run the block via source copy and on Pages.

Also stage a 72-character basename. With only horizontal fixes
the pending group reached 562 px and squeezed the log down to
zero at double text. Even without a file the last row ended
932 px below the log. Prevent the transcript contents from
shrinking inside the reversed column. Let the pending area
scroll above 10 rem and verify that both ends of the log can
be reached while a long name is pending.

### Chat checks

Run `npm run verify:example-installs -- --copy chat` for native,
Wasm and `doctor`. Use `npm run verify:example-installs -- --copy --run chat`
for the interactive test under strict CSP. The same check runs
in the site keyboard suite. It failed on the intercepted Enter
before the block change and on transcript reachability before
the vertical fix. Both isolated commands now pass.

The keyboard test covers `isComposing` and a separate keydown
between composition start and end. Neither sends the draft or
the pending file. Shift+Enter adds a newline, Enter sends both,
and the Send button appends a 72-character message. The test
checks the scroll endpoints and control bounds at 320 px with
100% and 200% text.

On optimized Pages in Chrome 159 and WebKit 26.5, the 320 px
test with double text retained 222 px of transcript height with
the long name pending and 558 px without it. The newest message
ended 32 px inside the viewport. No horizontal overflow remained
in the transcript or form in either writing direction. At 1366 px
Attach, the input and Send stayed on one line at both text sizes.
Both browsers removed a second file, sent the first on its own
and passed the drop and message order checks. Chromium axe checks
also passed on the Chinese page in light and dark modes.

The complete 117-route and 182-example run preceded this block
change. The final Pages build used the PR suite plus the focused
Chat checks. CSS, JS and Wasm together measured 1,739,934 gzip
bytes, including 44,800 bytes of CSS.
