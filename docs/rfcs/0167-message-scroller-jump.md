# RFC 0167: Message Scroller jump

- Baseline `c360006a`, Dioxus 0.7.10 and published 0.11.0
- Work in [M312](../../TODOs.md#m312-message-scroller-jump)

## Evidence

Open `/components/message-scroller?lang=en` at 320 by 560 px in
Touch with double text. Receive a message, then press Enter on
Jump to latest. Chrome 159 and WebKit 26.5 leave the viewport
at offset zero. Message 9 ends 714 px below the viewport even
though unread is false. Focus falls back to the document body.
Switching languages leaves the entire conversation in English.

The marker overlaps the jump button by 56 px. In Comfortable
the label is 73 px tall inside a 72 px button. Chrome forced
colors removes both focus shadows and neither has an outline.

## Decisions for this version

1. Give the viewport and jump button an inset keyboard outline.
   Let the button grow for wrapped labels. Preserve Touch sizing,
   class overrides, hidden state, button type and CLI parity.
2. Keep scroll policy in the example. Start with older messages.
   Appending while reading history should preserve the scroll
   position and show an unread count separate from the button.
   Use the mounted viewport to scroll on request and focus it
   before removing the button. At the bottom, follow new messages
   without moving focus. Scrolling back up pauses following.
   Keep message identities and unread state across language changes.

The current viewport already passes through mounted and scroll
events. Use Dioxus and the existing intent helpers. Keep the
`message-scroller` feature independent of scripts and app data.
Revisit the event surface if the copied example cannot implement
this behavior with `npm run verify:example-installs -- --copy --run message_scroller_chat`.

## Acceptance

Verify actual message bounds, focus, scroll offsets and unread
state after multiple appends, keyboard and pointer activation,
manual scrolling and a language switch. Check both directions,
Touch, double text, forced colors and the published install paths.
Run template parity, generated fixtures, strict CSP interactions,
hydration, workspace and site checks. Document the example's
policy in both guides and compare full and scoped CSS.

## Shared controls

The new regression test failed on the fixed button height.
`min-h-9` keeps the default height and yields to the Touch floor.
A long word can break inside the button. Both controls now draw
a 2 px keyboard outline 4 px inside the clipped frame. An app can
still override the minimum height and outline offset.

With the shared classes alone, Chrome 159 and WebKit 26.5 each
passed 36 cases at widths of 140, 206 and 310 px, with ordinary
and double text, English, Chinese and an unbroken label. Chrome
also ran with forced colors. The runtime check constrains the
button to a 92 px form and checks both label bounds and focus.
The generated site and preview stylesheets stayed unchanged.

`cargo test --workspace --all-features` passed 768 tests.
`npm run verify:runtime-interactions -- --csp` passed 62 fixtures
and `npm run verify:fullstack-hydration` matched 136 IDs on three
requests. The component still leaves scroll commands to the app.

## Reading and following

The old example reported `Follow` while showing the first row.
It now starts in `Hold`. The app reads the scroll event's metrics
and enters `Follow` within one CSS pixel of the bottom. Only then
does it clear the unread count. The button requests a scroll on
the mounted viewport. The list and viewport resize events keep
the latest message visible while following. All three event
handlers use Dioxus 0.7 and the viewport's existing `attributes`
prop. Direct `onmounted` and `onscroll` props failed with E0599.

The first fix passed the inner scroll checks. With Tab navigation
at 320 by 560 px, Touch and double text, WebKit still showed only
57% of the last message on the screen. Focusing the transcript
placed its top at 160 px and its bottom at 608 px. Capping its
height at `60dvh` moved the last message's bottom edge from 591
to 479 px. In landscape at 568 by 320 px, 15 px were still off
screen. Reducing the scroll margin from 5 to 3.75 rem kept the
transcript clear of the header and left 25 px below the last row.
The regression test now tabs through both controls and checks
the last message against both the transcript and the screen in
portrait and landscape. The marker sits beside the action or
wraps above it.

In Chrome 159 and WebKit 26.5, each engine passed 144 layouts
and 288 touchscreen taps across six widths, two text sizes,
three densities, both directions and both languages. After 25
appends the offset remained at 87 px. After a jump and 25 more
appends it stayed at the bottom through double text, changing
the window height from 560 to 410 and 740 px and switching
languages twice. Home paused following and End resumed it.

## Installs and size

The example needs `message-scroller` and `button`. Neither install
adds a script. The full, scoped and copied styles matched for
initial, unread and following states at 206 and 700 px in both
directions with forced colors on and off. Removing
`message_scroller.rs` from the scoped scan broke the scroll layout.

| CSS scan | Bytes at gzip level 9 |
| --- | ---: |
| Full crate | 19,553 |
| Scoped crate | 5,638 |
| Copied source | 5,561 |

The optimized site's JS, Wasm and CSS together grew from 1,801,753
to 1,806,668 bytes at gzip level 9. CSS grew from 46,275 to 46,309
bytes. The build completed with the existing version warning for
dx 0.7.12 and Dioxus 0.7.10. Native WebViews and screen readers
were not exercised.

Both `npm run verify:example-installs -- --run message_scroller_chat`
and the `--copy --run` variant passed with the workspace. The
checks use the site's clipboard output and run the resulting
apps under strict CSP. With the unread controls visible, both
languages passed contrast, nine-point Touch checks and axe
on all 33 presets.

For published 0.11.0, copy each language and installation mode
from the optimized Pages build into an isolated app. All four apps
passed the same scroll, focus and label checks under strict CSP
in Chromium 149 and WebKit 26.5. The older button needs `h-auto`
and the example supplies an inset focus outline for both controls.

`npm run verify:site-pages` checked the 117 routes and 404 page.
The PR site checks with `--webkit-search` passed in English and
Chinese at 320 and 375 px. The final workspace run passed 768
tests, Clippy with warnings denied, `npm run verify`, the registry
tests and CLI template parity.
