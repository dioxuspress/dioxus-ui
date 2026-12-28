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
