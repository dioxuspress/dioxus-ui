# RFC 0165: Diff divider and captions

- Baseline `0a3a6e49`, Dioxus 0.7.10 and published 0.11.0
- Work in [M310](../../TODOs.md#m310-diff-divider-and-captions)

## Evidence

Open `/components/diff?lang=en` at 320 by 560 px and set the root
font size to 200%. Chrome 159 and WebKit 26.5 give the frame 206 by
116 px. The bottom of each caption falls 117 px below the frame.
Home and End leave just 33 px of the 64 px grip visible. In Chrome
forced colors the focused grip loses its shadow, has no outline and
the divider turns white on white. Switching to Chinese leaves both
captions, the slider name and its readout in English.

## Decisions for this version

1. Keep the native LTR range from [RFC 0059](0059-display-components.md#diff)
   and the full 0 to 100 split. Inset only the grip near the edges
   to fit its focus ring. Draw the separator and keyboard outline in
   system colors when forced colors are active. Match the CLI template.
2. Scale the artwork with the frame and place both captions and the
   percentage outside the clipped layers. Translate the example and
   guides. Preserve the split when the language changes. Check the
   copied example with the published packages as well as the workspace.

The native range already supplies pointer and keyboard events in both
directions. Keep `diff` independent of other features and scripts.
Revisit input handling if the endpoint, click or drag checks in
`npm run verify:runtime-interactions -- --csp` fail.

## Acceptance

Check the real divider and clip separately from the grip at the middle
and limits. Exercise keyboard focus, forced colors, touch and dragging.
Run workspace tests, CLI parity, generated fixtures and `npm run verify`.
Test both languages at normal and double text size, LTR and RTL, on
optimized Pages and in standalone installs. Run
`npm run verify:example-installs -- --run diff_compare` and repeat
with `--copy`. Compare full, scoped and copied CSS.

## Shared divider

The SSR check first found both elements using the exact split. The
browser check measured the left side of the grip 16 px outside the
frame at Home. The fix uses half the grip's Tailwind size plus 2 px
for the ring. The divider and crop still use `--diff-position`
directly. This leaves the public API and dependency list unchanged.

Chrome 159 and WebKit 26.5 passed the endpoint checks, three steps
to 53%, a click near 75% and a drag back to zero. Chrome showed
a solid focus outline and a CanvasText divider in forced colors.
All 766 workspace tests, Clippy with warnings denied, template parity,
generated fixtures, `npm run verify` and 62 strict CSP interaction
fixtures passed. The hydration check matched 136 IDs on three requests.
