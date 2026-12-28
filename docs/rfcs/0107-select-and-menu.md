# RFC 0107: Select and Menu

- Baseline `a9a1b9ea`, Dioxus 0.7.10 and the 0.11.0 Web recipes
- Work tracked in [M252](../../TODOs.md#m252-select-and-menu)

## Reproduction

On the optimized site at 320 × 380, choose Touch on the Select page,
center the fruit trigger, click and press End. At 100% root font size
Chrome 159 shows the last option. WebKit 26.5 leaves focus on the
preview tab panel and moves the page by 3,340 px. At 200% both engines
move the page by 90 px on opening. The panel is 547 px tall. In Chrome
the final option starts at y = 458 even after End. The panel clips
overflow. The shared listbox calls `scrollIntoView` before placement.

Opening this example also fails axe `aria-required-children`. Hiding
only the decorative separator from the accessibility tree clears it.
The same check passes on the multiple list without a separator.

At 320 px wide and 150% text, the multiple Select and documentation
Menu need 384 and 360 px in 234 px. At 200% they need 512 and 480 px
in 206 px. Both fit at 100%. The native time zone field fits at all
three sizes. All four examples keep English labels in Chinese.

## Plan

1. Keep the existing Select API and placement algorithm. Bound the
   list to the available viewport, allow touch scrolling and wrap
   long options. Use the existing list-local scroll calculation.
   Keep keyboard input on the trigger after opening by pointer and
   leave intentional focus moves alone. Hide the visual separator
   from assistive technology. Update the crate and CLI template
   together. Test Home, End, reopening, a narrow trigger, class
   overrides, disabled choices and an open list under strict CSP.
2. Use the site's bilingual example flag and stable choice IDs.
   Keep the current field tokens, text scale and native picker.
   Left-align the fields in a fluid column. Give the multiple field
   a visible name, a compact summary and a wrapping list of chosen
   languages. Let the Menu reveal a short local guide for each item.
   Preserve choices and disclosure state across language switches.
   No new component, translation framework or router dependency.

Run the navigation check with Chrome and WebKit at 320 px, enlarged
text and Touch. Exercise selection, empty values, dismissal, disabled
options, keyboard navigation and a collapsed group. Check the copied
Web entry in crate and source mode with `verify:example-installs --run`.
Compare both with 0.11.0 and record differences. Check generated CSS,
parity, hydration and the optimized site with `--webkit-search`.

## Component results

The new browser check measured 68% of the original panel in view.
The Rust bounds and override test failed on the original classes.
After the change, Chrome 159 and WebKit 26.5 both kept the 320 × 380
page still. With 200% text the panel measured 256 × 364. End moved
its scroll offset from zero to 175 px, with the last 88 px option
fully visible. Returning to the first option, skipping Cherry, selecting
Grape and reopening on Grape worked. The open panel passed axe.

Tapping the trigger, pressing End, Home and End and tapping the last
option worked at five viewport and text size combinations per engine,
including 280 × 260 at 200%. Focusing another input immediately after
opening left that input focused. Existing source copies need both
`listbox.rs` and `select.rs` plus a Tailwind rebuild. The separator
is now decorative. Check any selectors that relied on its former role.
