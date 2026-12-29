# RFC 0135: Switch visibility and narrow layouts

- Baseline `ef33de3d`, Dioxus 0.7.10 and published 0.11.0
- Work tracked in [M280](../../TODOs.md#m280-switch)

## Evidence and decisions

The [baseline](../roadmap.md#next-candidate-for-m280) shows a missing
thumb and keyboard outline in forced colors. At 320 px with double
text, both languages overflow the settings preview. Wrapping alone
breaks two words in the first Touch label. A single column leaves
enough room for both words.

Use the system button text color for the thumb in forced colors.
Keep the browser's color adjustments and the keyboard outline used by
Button. Use one set of track and thumb rules for all three sizes in
the crate and the source template. Preserve the four public helpers,
caller overrides, normal tokens, raised appearance and motion options.
Check the generated CSS with checked, unchecked and disabled controls
in light and dark palettes. Test the three sizes in both directions
and measure the delivery cost of using one live Switch.

## Examples and verification

Choose the row layout from the example width and text size. Stack each
switch with its own label where space is tight. Reserve room for the
44 px Touch target and keep the settings descriptions, required badge
and optional count. Keep all text readable at double size without
hiding overflow. Check word breaks, focus, Space, Enter, label clicks
and state across language changes. Compare the installed crate and
copy examples, including 0.11.0, scoped CSS and strict CSP. Repeat
the 102-page survey and optimized Pages checks.
