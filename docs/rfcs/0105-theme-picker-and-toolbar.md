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
