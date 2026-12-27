# RFC 0106: Command input and install palette

- Baseline `ebe19b02`, Dioxus 0.7.10 and the 0.11.0 Web recipes
- Work tracked in [M251](../../TODOs.md#m251-command-input-and-examples)

## Findings

On `/components/command` in both languages, click the inline input
and type `bill`. Chrome 159 and WebKit 26.5 leave focus on the body
and the query empty. Tapping also fails. After programmatically filling
`billing`, clicking at the beginning leaves the caret at offset seven.
The runtime check sets focus directly. At 320 × 480 both browsers
also scroll the document down 76 px to show the first result on load.

The shared listbox cancels every mouse press, even on its own search
input. Highlighting calls `scrollIntoView` even when the user has
yet to interact with the palette. Both behaviors affect consumers.

Open the example dialog and choose “Copy dxui add command”. Chromium
149 reports `copy-cli` while the clipboard still reads `before` in
both languages. All actions report internal IDs. The examples advertise
shortcuts that have no handlers. The site already owns Ctrl or Cmd + K.

## Implementation and acceptance

1. Keep native input editing and preserve focus on option presses in
   the crate and source template. Reveal Command highlights inside
   the list without scrolling the document. Exercise real clicks,
   caret placement, typing, taps, filtered results and keyboard
   scrolling. Run the strict CSP runtime and parity checks. Leave
   menu, Select and Combobox behavior unchanged.
2. Keep stable IDs and search English and Chinese labels in both
   examples. Retain the inline query and human-readable choice across
   language changes. Show only working keys. In the dialog, offer real
   install commands for individual components and the full example.
   Use the Web clipboard only on activation, show the exact command
   for manual copying on failure and reset the query on reopening.
   Keep clipboard dependencies out of the inline recipe.

Check empty results, composition, Enter, Escape, focus restoration and
site search. Exercise permission denial and recovery, short viewports,
Touch and enlarged text. Run `npm run verify:example-installs -- --run
command_palette command_dialog` and repeat with `--copy`. Compare with
the published 0.11.0 installs. Run the optimized site checks with
`--webkit-search`. Keep the public API unchanged. Revisit input
customization if the labelled inputs fail the navigation checks.

## Input results

Replacing programmatic focus with a click made `npm run verify:csp`
fail with an inactive input. The new navigation check also failed at
76 px instead of zero. After the change both browsers started at zero
in both languages, accepted `bill` after a click and placed the caret
at zero after clicking the start of `billing`. Double-clicking selected
the word, typing replaced it and pressing an option kept input focus.

An intermediate check with a 100 px list at 200% CSS zoom showed
only 12.5% of the second option after ArrowDown. Layout scroll offsets
and viewport coordinates use different units under zoom. The script
now converts the delta and rounds outwards so WebKit also reveals the
last fractional pixel. `verify:site -- --navigation --webkit-search`
checks ArrowDown, End and Home, unchanged page position and the longer
site search list.
