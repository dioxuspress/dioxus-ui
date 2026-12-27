# RFC 0105: Theme picker and canvas toolbar

- Baseline `ef748e25`, Dioxus 0.7.10 and the 0.11.0 Web recipes
- Work tracked in [M250](../../TODOs.md#m250-theme-picker-and-toolbar)

## Findings

Select Touch at 320 px on the Chinese site. Chrome and WebKit show
English controls in both previews. The theme picker takes 282 px in
234 px at 150% root font size and 375 px in 206 px at 200%. The
toolbar takes 236 px in 206 px at 200%. Turning off Grid then pressing
Undo leaves Grid off. Fit only changes the last action string. One
of nine simulated Touch points misses Fit in both engines.

The picker reads a signal provided by the site shell. The copied Web
entry renders a density provider and the example without that shell.
Check the running application even if the Rust function type checks.

## Implementation

1. Share the site's existing theme signal. When no signal is provided,
   mount a local Theme Controller with the same persistence callback.
   Wrap the options, keep stable values and show the current choice
   including preset names. Repeating the current choice keeps it set.
   A single controller must own the document.
2. Reproduce the short Touch miss in an isolated ToolbarButton and
   ToolbarToggle. Use the existing density hit area where needed in
   the library and generated sources. Preserve layout, overrides and
   Comfortable sizing. Keep extra room for 0.11.0 in the example.
3. Render a canvas with a grid and a shape. Grid changes the lines,
   Snap moves the shape onto a grid point and Fit changes the scale.
   Keep a history of canvas states. Undo and Redo at either end must
   be unavailable without losing keyboard focus. A new change after
   Undo discards the redo branch. Keep the view and history on language
   switches. Use the site's typography, border and foreground tokens
   and one primary shape. Wrap the controls within the canvas width.

The issue with history belongs to this example. Keep the shared
roving group and public APIs unchanged unless the wrapped keyboard
checks in `npm run verify:site -- --navigation` fail.

## Acceptance

Check the header and picker in both directions, reload a stored theme,
follow the OS and switch languages. Check one tab stop, focus and
activation across rows, disabled history, undoing a zoom and branching.
Repeat narrow layouts through 200% text in both languages and check
hit points, contrast, preset coverage and compressed size. Exercise
both clipboard recipes with `npm run verify:example-installs -- --run
theme_controller_picker toolbar_workbench` and repeat with `--copy`
under strict CSP, including a separate published 0.11.0 check.

## Standalone picker

Running the old crate entry under strict CSP left `#main` empty.
The browser logged a panic looking for `Signal<Theme>`. The standalone
entry now uses the local signal. An app providing the signal must also
mount its own controller, as the site shell does. The header can select
a preset outside the three options without selecting a wrong button.
The site checks cover a stored choice and an active button pressed
twice. Chrome 159 and WebKit 26.5 also followed a simulated OS change
and wrapped a 64-character stored preset at 320 px with 200% text.

## Toolbar hit area

`npm run verify:controls` found one missed point each on Fit and G at
44 by 44 px. The 64 px action passed. For a separate size comparison,
use the SSR setup in `scripts/scoped-css-verify.mjs` with only `toolbar`
enabled and no default features. Render the two short controls in a
Touch toolbar and compare `ef748e25` with the fix. Chrome and WebKit
both missed the point 21 px below and to the right of center. Both
delivered all nine taps to each fixed control. The extra area uses
the existing Touch classes. `dxui init --crate --scoped` produced
byte-identical CSS at 20,861 bytes, or 4,244 bytes after minification
and gzip level 9. The broad scan measured 16,387 bytes compressed.

## Canvas behavior

Chrome and WebKit both moved focus to the page body when a focused
Undo button became disabled. `aria-disabled` keeps the action in the
toolbar's arrow navigation. Popping an empty history has no effect.
Both engines kept focus through 14 changes and 14 undos and mirrored
the horizontal arrows in RTL. The first version reserved a fixed
48 px for short labels. At 150% text, the 66 px Touch area extended
past the button. The minimum now grows with the root font.

The two optimized previews passed 144 layouts per engine across
320, 375 and 640 px, two languages, three densities and four text
sizes through 200%. Each engine delivered 432 simulated taps. The
36 theme options passed 144 Touch layouts. The 27 accessibility
and contrast checks included light, dark and Nord. The English
control survey fell from 94 to 92 matches, with only the picker
and toolbar leaving the list. The survey includes sample data.

The two local clipboard recipes and the same recipes installed using
the published 0.11.0 crate or CLI passed under strict CSP. All eight
Web apps used only the documented dependencies. The extra Touch hit
area in the library is still unreleased.

## Modal focus follow-up

Two full runs stopped in the existing workspace transfer dialog. In
one run the opener never regained focus. In the other, pressing Enter
on Cancel left the status unchanged. The latter also occurred once in
ten isolated runs. The transfer input normally receives initial focus.
In a separate test, focus Cancel one frame after clicking the trigger
and inspect focus two frames later. Cancel lost focus to the input
five times out of five on both `ef748e25` and `ed87c0f1` in each of
Chrome and WebKit. This timing also explains why pressing a button
before initial focus settles can send Enter to a different control.

Keep an existing focus inside the panel when the deferred focus
callback runs. When focus is outside, retain the existing preference
for a marked element, the first focusable child or the panel itself.
Keep the lock, Tab trap and restoration paths intact. Use the same
early focus test for the site and both standalone installs. Check
activation with the keyboard without refocusing the button. Repeat
the full site suite with the normal focus assertions intact.

## Verification

The new assertion failed on the previous build with Cancel inactive.
On the fixed build, all five opening-frame probes per engine kept
focus on the button. Chromium passed the updated transfer scenario
ten times and the original `checkAlertLanguage` from `ed87c0f1`
another twenty times. Source copies need the new `modal_focus.rs`.
The change is shared by Dialog, Alert Dialog, Sheet and Drawer.

The final optimized site's referenced assets measured 1,574,197
bytes at gzip level 9, up 7,660 bytes (0.49%) over `ef748e25`.
The total includes 1,510,602 bytes of WASM, 40,061 of CSS and
23,534 of JavaScript. These measurements include the bilingual
reference text. They do not measure the cost of an individual
component. Physical devices and native WebViews were not tested.
