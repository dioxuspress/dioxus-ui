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
