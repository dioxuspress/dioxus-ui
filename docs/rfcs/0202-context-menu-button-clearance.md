# RFC 0202: Context Menu button clearance

- Baseline `df7fb540`, Dioxus 0.7.10
- Work in [M347](../../TODOs.md#m347-context-menu-button-clearance)

## Evidence

[M346](0201-example-control-focus.md#repeated-taps) reproduced
an existing touch problem. Center the canvas button at 320 × 568
and double text. The 363 px menu moves up to y = 197 to fit the
viewport. A second tap at y = 262 opens Light. At 320 × 380 the
file menu can also cover its own button.

## Decision for this version

The examples already pass a positive `side_offset` equal to half
the button height plus a 12 px gap. This is enough information to
reserve the gap in the shared placement script. Reuse the space
above and below the point, including the 8 px viewport inset,
and expose the larger height to the menu before measuring it.
At y = 284 on a 568 px viewport the limit is 240 px. At y = 142
it is 382 px, so a 363 px panel needs no scrollbar.

Restrict the change to vertically positioned point menus with a
positive offset. Clear the limit when the offset returns to zero.
Preserve the viewport cap, vertical scrolling, CSS overrides and
usable menu space if the requested gap cannot fit. Update the
crate and CLI template together.

### Compatibility

An example-only limit caused a keyboard regression in the published
0.11.0 app. At 320 × 568 with 200% text, set the menu to 240 px
with vertical scrolling and press End. The 150% item ends at
y = 674, below the panel bottom of 560. The old listbox focuses
without scrolling. The development version reveals the focused
item inside the panel. Leave the snippets compatible with 0.11.0
and ship the fix with the component.

## Acceptance

Check both buttons in English and Chinese at 200% text. Repeat
the nine-point touch grid, outside presses, Escape, Home and End.
Verify the selected item is visible, opening a submenu still works
and a new context event releases the height limit. Test LTR and
RTL, both development installation modes and strict CSP.
