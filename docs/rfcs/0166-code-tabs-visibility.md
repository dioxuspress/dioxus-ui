# RFC 0166: Code Tabs visibility

- Baseline `921e54f4`, Dioxus 0.7.10 and published 0.11.0
- Work in [M311](../../TODOs.md#m311-code-tabs-visibility)

## Evidence

Open `/components/code-tabs?lang=en` at 320 by 560 px and set the
root font size to 200%. Chrome 159 and WebKit 26.5 place the selected
Typst button 316 px into a 206 px list, with no initial scroll.
In Touch, Markdown is 130 px wide inside an 88 px button. Enabling
flex wrapping in both engines puts the label back inside a 178 px
button and reveals all three choices.

Home and End move focus as expected. Chrome forced colors removes
the focus shadows from the buttons and panel. No outline replaces
them. Changing languages leaves the list name and the sample text
in English. The guides also use single braces in a LaTeX RSX string.

## Decisions for this version

1. Follow [Tabs](0125-tabs.md) for wrapping. Let a long label break
   inside one button. Preserve horizontal scrolling within code panels
   and allow an explicit single row. Keep focus inside the scroll
   boundary and give selection its own indicator in forced colors.
   Ship matching crate and CLI styles.
2. Translate the comparison and both guides. Keep the selected value
   on language changes and supply styles needed by published 0.11.0.
   Check that the guide code compiles and yields literal LaTeX braces.

The existing roving group already handles keyboard input. CSS can
reveal the initial selection without moving focus or scrolling the
page. Revisit that choice if the wrapped navigation checks in
`npm run verify:runtime-interactions -- --csp` fail. Keep the single
`code-tabs` feature and its existing script and dependencies.

## Acceptance

Check button and text bounds before pressing any key. Exercise
selection, focus, arrows, Home, End, Tab and the panel's independent
scroll position. Verify forced colors, Touch and class overrides.
Run the workspace, CLI parity, generated fixture and `npm run verify`
checks. Exercise both languages, both directions and double text on
optimized Pages. Compare the full and scoped styles and check both
install modes with `npm run verify:example-installs -- --run code_tabs_compare`
and its `--copy` variant.

## Shared component

The new class test failed on the missing wrap default. The previous
list also failed the browser width check at 172 px. Both engines
now fit an unbroken label and navigate across rows. A 2 px outline
sits 4 px inside the focused control, leaving the selection border
visible. Chrome forced colors keeps an underline on the selected
text even after Tab moves focus into the panel.

In WebKit an immediate keydown and keyup produced no horizontal
movement in either the panel or a plain scrollable div. Holding
Right scrolled both. The test waits for movement before keyup.
No new keyboard handler or dependency was needed.

The workspace passed all 767 tests and Clippy with warnings denied.
CLI template parity, generated fixtures and `npm run verify` passed.
Hydration matched 136 IDs on three requests.
