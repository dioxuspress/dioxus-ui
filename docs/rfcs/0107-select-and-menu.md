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

## Keyboard focus in the site

At 320 × 480 and 200% text, center Menu, focus its last button and
move backwards with Shift+Tab. In Chrome and WebKit the fixed header
ends at y = 113 and the Button row occupies y = 12 to 100. Both it
and the group toggle disappear behind the header. Document scroll
padding fixed Chrome but left the row at y = 61 in WebKit. Applying
a scroll margin to the controls put the row at y = 117 in both.
Reserve the header height, border and focus ring for preview navigation
on the site. Keep this header allowance out of the copied example.

## Example results

In both languages the fruit, language list, city and active guide
survive a language switch. Clearing all languages restores the prompt.
The multiple recipe uses a native label so it still needs only
`select`. Menu shows a local command, including while its active item
is collapsed. All five displayed commands ran in temporary projects
with both the development CLI and published dxui 0.11.0.

The four previews fit 206 px at 320 px with 200% text, including
all five selected languages. On optimized Pages output, Chrome 159
and WebKit 26.5 each passed 168 layout checks, 324 Touch hit probes
and 14 simulated taps. Chromium passed 288 Touch layouts across 36
theme settings and 42 axe checks across light, dark and Nord. The
survey of unchanged English control text now flags 86 of 182 previews,
down from 90. It includes sample data.

## Delivery

Build each example in isolation with default features disabled. Render
the Chinese Touch example with SSR and compare `dxui init --crate` with
`dxui init --crate --scoped`. Computed styles matched in the default
and raised treatments. The sizes below use minification and gzip level
nine. Only the two Select scans include the shared listbox.

| Example | Features | Broad CSS (bytes) | Scoped CSS (bytes) |
| --- | --- | ---: | ---: |
| Fruit | `select,label` | 16,500 | 5,368 |
| Languages | `select` | 16,500 | 5,273 |
| Time zone | `native-select,label` | 16,458 | 4,434 |
| Documentation | `menu` | 16,458 | 4,633 |

The full site's active WASM, CSS and JavaScript assets grew from
1,579,355 to 1,583,271 bytes at gzip level nine (+0.25%). The new
total includes 1,519,353 bytes of WASM, 40,273 of CSS and 23,645
of JavaScript.

## Installation and input

Both `verify:example-installs --run` modes passed EN/ZH clipboard
checks and ran all four Chinese Web entries under strict CSP. The
same eight entries built and passed the normal Touch interactions
with the published 0.11.0 crate and CLI.

At 320 × 380 with 200% text on the published 0.11.0 builds,
End still left the last option's bottom at y = 546 in a 547 px panel
with hidden overflow in both installs. Use the development crate or
refresh the two source files from `a7242387` and rebuild Tailwind for
the viewport fix.

On the optimized site at 320 × 480 both browsers ignored simulated
composition keys and a dispatched click on disabled Cherry. A Chinese
prefix selected Grape after Enter. With 200% text, a wheel scroll
reached the bottom of the list while the page stayed still. A tap
selected None. These checks used desktop browsers. Physical devices,
native WebViews, screen readers and Firefox were outside this run.
