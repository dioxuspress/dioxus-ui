# RFC 0159: Toast targets and dismissal focus

- Baseline: `9a60b05f`, Dioxus 0.7.10 and published 0.11.0
- Work: [M304](../../TODOs.md#m304-toast-targets-and-dismissal-focus)

## Evidence

Open `/components/toast?lang=en` at 320 by 560 px and select Touch
on both examples. In Chrome 159 and WebKit 26.5 the empty region
intercepts a hit at (160, 555). Open each example and sample nine
points at offsets of 0 and ±21 px from each button's center. Undo
passes in all 33 presets. Close misses corners in 28, Info in 24.
At double text the close target passes, but the right edge of
“Build succeeded” extends 22.73 px into it. Right-aligned text
overlaps by 12 px at normal size and 24 px at double size.

Wrap each preview in a form and count prevented submits. Enter on
Archive message or Success submits once. Closing with the keyboard
leaves focus on the body. Changing language leaves the triggers,
messages and dismissal feedback in English.

## Decisions for this version

1. Fix the default classes in the crate and Toast template together.
   Pass clicks through empty space, keep open messages interactive
   and reserve the close target's width at Touch density. Use the
   same square hit area as Attachment inside the rounded control.
   Exercise the original demos against these defaults before changing
   the recipes. Keep class overrides and the public API intact.
2. Localize both examples and the copied apps. Declare non-submit
   buttons and expose the current placement. Keep the notification
   mounted across a language change. Return focus to its trigger on
   explicit dismissal only. A timeout must leave outside focus alone.
   Use a labelled button for a translated close action on 0.11.0,
   where `ToastClose` has a fixed English accessible name.

## Acceptance

Check default, Touch and custom classes with SSR, the CLI parity
and generated fixture tests and a browser. Repeat the geometry
check at 100% and 200% in both directions. Run `npm run verify`,
`npm run verify:site -- --navigation` and
`npm run verify:example-installs -- --run toast_undo toast_variants`.
Repeat the installs with `--copy`. Test both languages under strict
CSP with the published crate and CLI, including pause and timeout.

## Shared defaults

The new SSR test failed on the old viewport. The crate and template
now keep the 28 px close button at default density and add a square
hit area inside the rounded 44 px button at Touch density. The
content column ends 4 px before the button, or 8 px at double text.
Custom padding and target classes still win.

With the original examples and updated defaults, Chrome and WebKit
each accepted all nine points on both close buttons in 33 themes and
18 simulated taps on the default theme. The empty region let the
bottom hit through. Info still missed a corner in 24 presets.

For a scrolling control, duplicate the message in the DOM and set
each title to an unbroken 240 characters. Both messages still fit
within 560 px. At 1,200 characters the stack scrolls vertically
without horizontal overflow and focusing its last button brings it
into view. `npm run verify:runtime-interactions -- --csp` passed
all 59 fixtures, including the Touch title and close target check.
