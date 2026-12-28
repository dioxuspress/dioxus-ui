# RFC 0110: Menubar

- Baseline `5c08c2b`, Dioxus 0.7.10 and published Web recipes 0.11.0
- Work tracked in [M255](../../TODOs.md#m255-menubar)

## Reproduction

Open Menubar at 320 × 380, select Touch on both previews and set
the root text size to 200%. Chrome 159 and WebKit 26.5 both report
378 px of document width. At normal size, 44 px triggers extend
past the 40 px bar. These are measurements of the editor in both
engines after trying three layouts in the browser.

| Trigger padding per side | 100% | 150% | 200% |
| --- | ---: | ---: | ---: |
| Original, fixed height | 40 | 60 | 80 |
| Wrap with 0.75 rem | 54 | 152 | 298 |
| Wrap with 0.5 rem and 0.125 rem vertical bar padding | 50 | 74 | 194 |

The last row fits two triggers together at 200%. At normal size
Chrome misses the bottom right corner of File and Edit when probing
21 px each way from center. A 48 px width floor fixes those misses.
Test the existing Touch hit area too, including themes with larger radii.

In RTL the check has 16 px of padding for a mark ending at 48 px.
Replace the first submenu label with `longprojectname1234567890`.
The right edge reaches 426 px. On File send ArrowRight and ArrowDown
with `isComposing`. Both navigate. Disable the only trigger with
`tabindex="0"` and the bar has no enabled Tab stop.

## Plan

1. Size the bar by its rows. Keep a 40 px default minimum, the 44 px
   Touch target and one logical sequence of enabled triggers. Let a
   single long label wrap. Use the Dropdown bounds and logical spacing
   for both menu levels. Preserve class overrides and update the CLI
   template. Guard composition and maintain one Tab stop after changes
   to the trigger list. Check both writing directions, focus, corner
   hits and Escape in both engines. No new placement or focus system.
2. Turn the two examples into a note with line editing and a project
   file browser with nested choices and layout controls. Keep the
   menu above the content, use foreground text, muted line numbers,
   primary file icons and a border matching the bar. Use the current
   proportional and code fonts. Keep state local across language
   changes. Test both Web recipes with only `menubar` enabled.

Run the site navigation checks with `--webkit-search`, the runtime
and template suites, strict CSP and the generated fixture. Check the
optimized site and compare the clipboard installs against 0.11.0.

## Component results

The editor stays on one row through 150% and uses two at 200%.
The default bar is still 40 px tall. Touch uses the existing
centered hit area so short labels keep their corners without
widening every button. A single unbroken trigger at 200% wrapped
within 188 px. Both levels use the width bounds from Dropdown.

ArrowDown now runs alongside horizontal navigation in the Menubar
script, so they share the same composition and key code 229 guards.
The existing observer also watches disabled attributes on this bar.
When the current Tab stop disappears, the first enabled trigger takes
its place. The controlled preview checks the default layout at 120 px.

Before changing either example, Chrome 159 and WebKit 26.5 each
passed 240 trigger measurements, 720 hit probes and 24 panel checks
across both directions. Refresh `menubar.rs` and regenerate Tailwind
in source copies. Review fixed heights and use logical insets for
custom marks and hints.

## Editor and workspace

The editor starts with two lines of a three-line sample. New note
clears them, Open sample restores all three and Edit adds or removes
one at a time. Each command disables at its limit. The View checkbox
and Ctrl+/ control the line numbers. The listener sits on the editor
wrapper, so the shortcut has no effect in the workspace. It ignores
composition, repeat keys and extra modifiers.

Project opens Atlas or Orbit in a submenu. Layout switches the three
files between a list and a grid. Reset returns to the Atlas list.
Both examples keep choices across language changes. Neither example
reads or writes user files.

At 320 × 380 with 200% text, three columns gave each file just 41 px.
The grid now switches to two 86 px columns. The note narrows the gutter
and uses the code font only for line numbers. Keeping it for the title
still broke the word “checklist” across lines in WebKit. Chrome and
WebKit each passed 18 combinations of width, language and text size
for the sample words and filenames.

The short Chinese label initially left only 39 px for the shortcut
and pushed the slash onto its own line. Let the fixed Ctrl+/ hint
use its full width in this example. Both engines displayed it on
one line in both languages at 100%, 150% and 200%.

## Delivery

Both examples enable only `menubar` with default features off. Compare
`dxui init --crate` against `dxui init --crate --scoped` in isolated
projects. The computed styles of the Chinese Touch examples with
panels revealed matched on default and raised surfaces. These numbers
are minified CSS bytes with gzip level nine.

| Example | Broad | Scoped |
| --- | ---: | ---: |
| Editor | 16,633 | 5,338 |
| Workspace | 16,656 | 5,393 |

Keep `h-auto flex-wrap` on the two examples while the install panel
targets 0.11.0. The published crate and source copies both ran the
Chinese Web examples under strict CSP. In both published apps a
composing ArrowRight on File still moves focus to Edit. At 200% in
RTL, the inset is 16 px and the check extends to 48 px. With the
development version focus stays on File and the inset is 64 px.

Run `npm run verify:example-installs -- --run menubar_editor menubar_submenu`
and repeat with `--copy` to check the local paths. Test the published
version separately with the registry crate and the matching CLI.

## Site checks

At `4c6dabbf` the site shipped 1,596,979 bytes of CSS, JavaScript and WebAssembly
compressed with gzip level nine, up from 1,591,945 (+0.32%). The
control text survey flags 81 of 182 previews, down from 83. This
count includes sample data. Both Menubar examples left the list.

Chrome and WebKit each passed 270 simulated taps. Chromium passed
144 Touch layouts across 36 theme settings and 42 axe checks in
light, dark and Nord. The two engines passed 240 trigger measurements
and 24 panel checks each with the pointer parked outside the panels.
An additional WebKit run with the pointer over Reset moved focus
away from Open after scrolling. See the follow-up below. These
tests do not cover physical devices, native WebViews, screen readers
or Firefox.

## Follow-up on 4c6dabbf

At 320 × 380 with Touch and 200% text, place the cursor at (278, 190)
or (270, 190). Scroll Project to the center and immediately open it
by keyboard. WebKit 26.5 sends a trusted mouse pointermove over Reset
about 100 ms after the scroll. Focus moves from Open to Reset in six
of six trials. At 390 × 700 with normal text the same sequence over
Layout switches menus in three of three trials. Moving the cursor off
the bar and panel or opening 160 ms later leaves focus on Open.
Chrome 159 keeps focus on Open in both cases.

WebKit reported zero movement for both a mouse move and a scroll.
The scroll event had no coalesced samples. Moving the mouse by a
pixel had one. Filtering only the empty mouse events in a browser
experiment kept focus on Open and preserved real hover in both
engines. Check this in the menu list and on the bar. Leave other
pointer types, script dispatch and browsers without the sample API
alone. Avoid timing thresholds and page-wide pointer tracking.
Check real hover after the scroll, submenu keys, both templates,
the Web installs and strict CSP.

### Results

The menu list and the bar now ignore a trusted mouse pointermove
only when both movement deltas are zero and `getCoalescedEvents()`
returns an empty array. The check is local to those listeners. It
does not cancel the event. Browsers without that API keep the previous
behavior. The same applies to touch, pen and script-generated events.

On the optimized build, Chrome and WebKit each kept focus on Open in
24 trials across the two screen sizes, including the nine immediate
opens that previously failed in WebKit. Moving the pointer still
focused Reset or switched to Layout. Both engines passed the original
240 trigger measurements, 24 panel checks and 270 simulated taps.
The fix adds 73 compressed bytes for a total of 1,597,052. Refresh
`listbox.rs` and `menubar.rs` for source copies.
