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
