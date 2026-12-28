# RFC 0111: Context Menu

- Baseline `cc00da35`, Dioxus 0.7.10 and published Web recipes 0.11.0
- Work tracked in [M256](../../TODOs.md#m256-context-menu)

## Reproduction

At 320 × 380 on the M255 Context Menu page, neither example has
a focusable child. Both wrappers have a Tab index of −1. Set the
index to zero, focus each wrapper and press Shift+F10. Both menus
open. Sending the same key with `isComposing` also opens them.

Select Touch, set the preview direction to RTL and enlarge text
to 200%. Chrome 159 and WebKit 26.5 report a 16 px inset for a
check ending at 48 px. The canvas menu reaches x = 319.3. The
previous Dropdown sizing experiment brings that edge back to 312.
The submenu fits at its original label length. Try an unbroken
filename there too.

## Plan

1. Guard the Web shortcut during composition, including key code
   229. Keep native context events, descendant handlers and pointer
   coordinates. Use the Dropdown width bounds, logical spacing
   and wrapping for the root and nested panels. Test explicit class
   overrides, both directions, focus return, the CLI template,
   generated copies, strict CSP and hydration.
2. Keep the wrapper neutral so a list of controls gets no extra
   Tab stop. Put a visible native menu button in each example.
   Use controlled opening and viewport coordinates for the button
   on both Web installation paths. Right-click elsewhere in the
   preview still uses the pointer. Cover Tab, Shift+F10, keyboard
   activation, taps, Escape and nested choices in both languages.

## Example design

Use a file row with a folded page icon, title and star, then an
actions button at the inline end. Let the user duplicate the file,
remove its copy and toggle the star. Pair it with a small landscape
print. Change its light in a submenu and zoom the artwork using
radio items. Keep the print frame fixed. Show the current light
and magnification in the caption beside the menu button.

Use the current sans face, tabular percentages, foreground titles,
muted captions and existing border, background and ring tokens.
Confine the richer colors to the print. Keep every change local
and preserve it across language changes. Run the navigation and
WebKit checks, then compare local and published crate and copy
installs with only `context-menu` selected.

## Component results

Before changing the examples, run `checkContextMenuPanel` from
`scripts/site-verify.mjs` against the M255 build. The browser
reports that the composing event was canceled. The new Rust test
`context_menu_panels_and_insets_respect_overrides` also fails on
the missing width bound. Both now pass. A regular Shift+F10 still
opens the menu and two Escapes from the submenu restore focus.

Chrome 159 and WebKit 26.5 each passed 72 panel measurements across
240, 320, 390 and 1024 px widths, both directions and 100%, 150%
and 200% text. The original canvas menu ends at x = 312.3 in the
320 px case. The RTL checkbox now has 64 px of space with a mark
ending at 48 px. Home and End still use the panel scroll area.
Refresh `context_menu.rs` and rebuild Tailwind for source copies.
Review physical padding and margin overrides for marks and hints.

## Two working examples

The file preview now has one keyboard stop. Press S on the file
button to star the original. Duplicate and Delete copy are mutually
exclusive. Changing the light updates five fills in the landscape
and zoom changes the scale of the scene inside the same view box.
The file and landscape both keep their state when changing languages.

The first 320 px layout gave the file name one letter per line at
200% text. Fix the size of the icon button at 48 px, hide the
decorative file icon when the row is narrower than 13 em and let
the label take the remaining space. Chrome and WebKit each kept
words intact in 96 measurements across four widths, two directions,
three font sizes and two languages. Both passed 144 panel checks.

Opening at the bottom of the button worked near the top of the
screen. At 320 × 640 the menu flipped up and covered the same
button. Use its center plus a side offset of half the measured
height. While open, let a second press reach the outside of the
panel so its click does not reopen the menu. On touch, both engines
sent a synthetic click to the button after the menu closed. Cancel
the default touch end only on the surrounding span. Keep a 12 px
gap from the menu to avoid hitting its first item when tapping
near the button edge.

Chrome 159 and WebKit 26.5 each passed 216 simulated taps at nine
points per button in both languages, in light, dark and Nord. The
standalone Chromium 149 headless shell crashed with SIGBUS during
touch injection on macOS. The site regression checks the second
press by mouse in Chromium and by touch in WebKit.

## Follow-up on repeated right-clicks

Place a context trigger inside a focusable ancestor such as the
site's preview tab panel. Watch the menu's `hidden` attribute.
Right-click twice at different positions in the trigger. In both
Chrome 159 and WebKit 26.5 the second mouse press focuses the tab
panel before `contextmenu`. The menu closes and opens again. This
also reproduces on the M255 site in Chromium 149. The existing Web
fixture, which has no such ancestor, passes.

Canceling the default action of the second right mouse press in a
browser experiment prevents the focus transfer and both mutations.
Now open from the button first, then right-click the file. The
pointer is at y = 385 but the menu starts at 409 in both engines.
The point updates while the 24 px button offset remains.

In M256.3 preserve focus only on repeated context clicks inside the
open trigger. Send the current offset with a live point update.
Check both entry paths without closing between them, including
focus, actual coordinates, the absence of hidden transitions and
ordinary dismissal. Keep the existing rectangle and element paths.

### Repositioning results

With the final button gap the offset is 36 px. The new site test
opens from the button and right-clicks twice on the file. On
`544aa5fb` both final coordinates looked correct, but the observer
recorded four changes to `hidden`.

The existing pointer handler now prevents the focus transfer for
context clicks inside an open trigger. The live point message carries
x, y and the current side offset together. The previous comparison
only tracked x and y. The four-coordinate rectangle message remains
unchanged. Update the shared `anchored_overlay.rs` in source copies.

In Chromium and WebKit the same test now observes no hidden
transitions. Both coordinates are within one pixel of the pointer
each time, the first item keeps focus and an ordinary click outside
the menu still dismisses it.

## Delivery and site checks

The clipboard examples select only `context-menu` with default
features off. The local crate and source copy both passed
`npm run verify:example-installs -- --run context_menu_basic context_menu_submenu`
and its `--copy` counterpart. A separate run of the four Chinese
Web apps used the registry crate and CLI at 0.11.0 under strict
CSP. They support the example actions. The fixes in this RFC
require the development components.

Compare `dxui init --crate` with `dxui init --crate --scoped`
on the two isolated Touch examples. Reveal both panel levels in
SSR markup, compare computed styles on default and raised surfaces,
then minify CSS and compress at gzip level nine.

| Example | Broad scan | Scoped scan | Elements compared |
| --- | ---: | ---: | ---: |
| File | 16,729 B | 5,383 B | 17 |
| Landscape | 16,696 B | 5,488 B | 32 |

The styles matched. The scoped scans include the menu helpers
and omit Button, Dropdown and Dialog. These are stylesheet sizes
for the individual examples. The optimized site’s CSS, JavaScript
and WebAssembly together went from 1,597,052 to 1,609,867 bytes
at the same compression level (+0.80%).

The site checks covered 144 Touch layouts across 36 theme settings
and 24 axe scans across light, dark and Nord. Switching languages
now changes both previews. Among the 182 examples the count with
unchanged English body text fell from 105 to 103. The control
survey still flags 81 previews because neither original trigger
had a control. Both counts include sample data.

The browser probes do not cover physical devices, native WebViews,
screen readers or Firefox.
