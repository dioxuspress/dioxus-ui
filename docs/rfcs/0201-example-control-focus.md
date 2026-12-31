# RFC 0201: Example control focus

- Baseline `44ffb059`, Dioxus 0.7.10
- Work in [M346](../../TODOs.md#m346-example-control-focus)

## Evidence

Choose Pastel at 375 × 660 in Chromium 149. Focus Hide photo,
Copy link, File actions and Canvas actions with the keyboard.
Deny clipboard writes, activate Copy link and Tab to the read-only
address. In both languages all five solid two-pixel outlines
measure 1.37:1 against the background. Sample the middle of the
left edge and compare with the pixel 6 px outside the control.

## Decision for this version

The four snippets own the five uses of `focus-visible:outline-ring`
in `site/src/examples`. Use the existing `--dxui-focus` override
with `--foreground` as its fallback. Preserve the Avatar button's
2 px gap and the other controls' flush outlines. Keep the same
Rust features, templates, dependencies and public components.
Revisit the primitives if a failing case survives removal of the
example classes.

## Acceptance

Exercise the site and both installation modes. Check the actual
keyboard target after toggling the image, tabbing to the address,
selecting a menu item and dismissing a menu. Verify the custom
color and require at least 3:1 against the adjacent background
in each preset. Check forced colors, double text and both writing
directions. Preserve clipboard retry, outside press and repeated
taps. Run the copied English and Chinese snippets with 0.11.0
under strict CSP.
