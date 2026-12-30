# RFC 0181: Input Group focus

- Baseline `72519f3c`, Dioxus 0.7.10
- Work in [M326](../../TODOs.md#m326-input-group-focus)

## Evidence

In Chromium 149 on the optimized Input Group page, focus Search
components and press Tab. The group clips three sides of the
Clear button's shadow. With forced colors, both shadows disappear.
Neither the group nor the button has an outline. The caret is
the only indication of focus and disappears on Tab.

At 320 px and 200% text the Website field has 70 px left after
the prefix. Padding consumes 48 px of it. In right-to-left layout
both addon separators move to the outside edge and the browser
displays the slashes before the protocol name.

## Decision for this version

Keep the group's normal and invalid rings. Give it a visible
outline in forced colors and draw the focused action's outline
inside the button in both palettes. Check the default height
outside the demo grid. Use logical borders for Start and End.
Keep the protocol in reading order and limit padding in the
example so a small field can still display several characters.

The native button already takes focus, clears the value and
returns focus to the input. Keep that event handling in the app.
Use static utilities in the component and CLI template without
adding features, dependencies or runtime code.

## Acceptance

Reproduce the failures with class and browser tests first. Check
Tab, Enter, focus return, re-enabling Clear and error descriptions
with both languages, directions, enlarged text and all densities.
Compare broad and scoped Tailwind scans and both installation modes.
Check SSR, hydration, strict CSP and the optimized site. Record
cost and platform limits here.
