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

## Browser results

All ten language and control combinations failed to pick up a
navy override on the baseline. Check focus after the keyboard
action without calling `focus()` again. All ten now pass.
The two-pixel outlines retain their original offsets.

At 375 × 660 in Chromium 149, Pastel now measures 18.10:1.
Across 33 presets and both languages, the lowest of the 330
readings was 5.45:1 in Valentine. No low contrast text or axe
violations appeared on these three pages during the sweep.

At widths of 320, 375, 530, 768 and 1366 px, test both languages,
normal and double text, LTR and RTL. Chrome 159 passed 600 checks
including light and dark forced colors. WebKit 26.5 passed 200.
Chromium denied clipboard writes and allowed a retry. WebKit
allowed writes by default, so the fallback check simulated an
unavailable clipboard API.

### Repeated taps

Compare the previous and updated builds at 320 × 568. In each
engine the same 36 of 144 menu opening points were covered after
opening. All 36 were in Canvas actions at double text. Tapping
outside closed those menus. A second tap on every exposed point
closed its menu. The Avatar photo toggled at all nine points.

In a separate Chromium experiment, center the two buttons at
25%, 50% and 75% of heights 380, 568 and 740 px with double text.
Six of 18 menus overlapped their buttons. Limiting each panel to
the larger space above or below the button kept a 12 px gap in
all 18 cases and End revealed the last item. Track this placement
change in [M347](../roadmap.md#next-candidate-for-m347).

## Cost

No feature or dependency changes. With gzip level 9 the optimized
Pages CSS stayed at 49,231 bytes. The combined JS, Wasm and CSS
changed from 1,845,425 to 1,845,413 bytes. These totals describe
the whole site.

## Verification

Formatting, Clippy, 804 workspace tests, registry, template
parity, class merging and `npm run verify` passed. The optimized
Pages PR check covered 117 routes in both languages at 320 and
375 px. Hydration, motion and 62 interaction fixtures passed,
including the strict CSP run.

Run `npm run verify:example-installs -- --run avatar_basic tooltip_basic context_menu_basic context_menu_submenu`
and repeat with `--copy`. All eight local Web apps passed with
the bilingual clipboard checks and strict CSP. Both installation
modes also passed native checks.

Scoped CSS and the generated fixture smoke test passed. When
checking the default outline in a standalone app, compare it
with the resolved `--foreground`. A native button can inherit
different text colors from the host page.

Copy the displayed source, manifest, commands and Web entry
from the optimized Pages build. All 16 standalone apps with
the published 0.11.0 crate or CLI passed under strict CSP in
Chromium 149 and WebKit 26.5. Check keyboard actions, fallback
and custom colors, Escape and overflow at double text.

The build reported dx 0.7.12 with Dioxus 0.7.10 and the `block`
0.1.6 compatibility warning. Touch and forced colors were emulated.
No physical devices, native WebViews or screen readers were tested.
