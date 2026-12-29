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

## Empty results

Typing `zzz` in the inline example, dialog or site search produced
an axe `aria-required-children` violation in each listbox. Moving the
plain message out of the list cleared all three failures in the same
running build. Keep `CommandList` mounted and render `CommandEmpty`
beside it. Apply the same pattern in the interaction fixture. Retain
the live result status, check the empty states with axe and verify
that Enter cannot activate a stale result. This composition also works
with 0.11.0 and preserves the component API.

## Example results

In either language, ` se ` returns Search and Settings. Selecting
Settings and changing languages keeps both the query and the choice.
The return key mark follows the highlighted option. The dialog lists
the exact commands, including `dxui add command button dialog` for the
complete example. Only the dialog needs Clipboard API bindings. With
write permission denied, the clipboard was unchanged and clicking the
fallback selected the entire command in both languages. Restoring
permission allowed the next selection to copy normally. Delaying the
first write notification until after a second selection left the
newer result intact on four runs.

At 320 × 320 with 200% text, a 60dvh list left the last 3 px of the
dialog below the viewport. Reserving the input height and bottom
margin fixed all six failing combinations per browser. On the optimized
build, Chrome 159 and WebKit 26.5 each passed 168 layout checks across
language, density, viewport and text size, plus 234 Touch hit probes.
Both selected all four commands by touch. These were simulated taps.

Chromium passed 45 contrast and axe checks across light, dark and Nord
with selection, empty results, open dialog and copied states. During
the opening fade, five out of six immediate axe runs reported contrast
below the threshold. All six passed at full opacity. The check now
waits for the computed opacity, as it already did for site search.
All 144 Touch preview layouts across 36 theme choices fit. The bilingual
survey now flags 90 of 182 previews, down from 92. The two changed
previews were the two Command examples. The survey includes sample data.

## Delivery

For each Touch example, build an isolated SSR app with the listed
features and default features disabled. Compare `dxui init --crate`
with `dxui init --crate --scoped`, minify and gzip at level nine.
Computed styles agreed across all 29 elements of each example in
both default and raised mode.

| Example | Broad CSS (bytes) | Scoped CSS (bytes) |
| --- | ---: | ---: |
| Inline, `command` | 16,422 | 4,468 |
| Dialog, `command,button,dialog` | 16,523 | 6,165 |

Neither scoped scan includes Kbd. The inline scan also excludes Button
and Dialog. The entire optimized documentation site grew from 1,574,197
to 1,579,355 bytes at gzip level nine (+0.33%). The new total includes
1,515,587 bytes of WASM, 40,146 of CSS and 23,622 of JavaScript.

## Install checks

All four displayed commands passed `cargo check` for WASM in fresh
source projects with both the current CLI and dxui 0.11.0. Adding
Command alone left Button, Dialog, Kbd and Theme Controller out.
The dialog recipe declares the Web dependencies for copying text.
Use the full example manifest when installing that demo.

Both local Web recipes passed in crate and source mode under strict
CSP, including click focus and real clipboard reads. Repeating with
the published 0.11.0 crate and CLI confirmed that an initial click
still leaves the inline input unfocused in both installs. Starting
with Tab on a fresh load worked. Both published dialogs copied the
full install command. Existing copies can take `listbox.rs` from
`e4dd83ad`. Crate users need a build containing the fix.

These checks used desktop browsers. Native WebViews, physical touch
devices, Firefox and screen readers were outside this run.
