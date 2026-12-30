# RFC 0162: Fab speed dial

- Baseline: `4d7c2e9a`, Dioxus 0.7.10 and published 0.11.0
- Work: [M307](../../TODOs.md#m307-fab-speed-dial)

## Evidence

Open `/components/fab?lang=en` in Chrome 159 or WebKit 26.5 at
320 by 560 px. Press Enter on Create, then Enter or Space on Photo.
Two frames after the dial closes, the document body has focus.
Escape returns focus to Create. In Chrome with forced colors, neither
button has a visible outline or shadow when focused from the keyboard.

At normal size the three labels fit in the 262 px frame. With
double text the frame is 206 px wide and the Photo label starts
46 px outside it. Removing the clipping and reducing the frame
padding to 12 px still leaves 26 px outside. Reducing the icon and
gap to 52 and 8 px and the label padding to 6 px per side leaves
46 px to spare. Changing languages keeps the English buttons and
result. The trigger icon appears separately in the accessibility tree.

## Decisions for this version

1. Restore focus only when closing a dial whose actions still have
   focus. Preserve a caller's focus transfer and a controlled dial
   that stays open. Keep native buttons, the existing callback order
   and the mounted trigger. Keep keyboard focus visible in forced
   colors and accommodate long labels in the crate and CLI template.
2. Localize the example, including copied code. Keep the selected
   action across language changes and announce the visible result.
   Give the phone frame room to grow and keep all targets at least
   44 px wide and tall at normal and enlarged sizes.

Keep the single `fab` feature and avoid a new browser script. Revisit
that decision if the strict CSP interaction tests cannot distinguish
an unmounted action from a deliberate focus transfer. Verify 0.11.0
separately. A published binary cannot pick up a local component fix.

## Acceptance

Run `npm run verify:runtime-interactions -- --csp`, Rust tests,
template parity, generated fixtures and `npm run verify`. Check
Escape, Tab, action selection, refused closure and focus transfer.
Exercise the optimized Pages build in both languages and directions,
up to 200% text, with keyboard and touch. Run `npm run
verify:example-installs -- --run fab_speed_dial` and repeat with
`--copy`. Check published installs and compare scoped and full CSS.

## Shared component

The new Rust width test failed on the old inline wrapper. The new
runtime check also failed after Space removed Photo. Track focus
entering and leaving the action group and restore it on an actual
close. Both Chrome and WebKit returned focus to Create after Escape
and Space, let Note focus an editor and kept focus on a pinned action.
An unbroken 30-character label fit at 206 px and double text in both
directions. Chrome showed solid keyboard outlines in forced colors.

The Rust workspace passed 762 tests, including the registry and
template parity tests. The generated fixtures, `npm run verify` and
59 runtime interaction fixtures under strict CSP passed. The fix uses
the existing Dioxus events and mounted trigger, with no new dependency.

In a separate 0.11.0 app, passing a mounted listener through the
trigger's attributes preserved Escape and allowed the example to
focus the trigger after Enter and Space. Use that fallback in the
example while supporting the published version.
