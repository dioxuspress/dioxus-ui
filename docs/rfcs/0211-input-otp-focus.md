# RFC 0211: Input OTP focus

- Baseline `7f0866f3`, Dioxus 0.7.10
- Work in [M356](../../TODOs.md#m356-input-otp-focus)

## Evidence

In the Pastel preview at 375 × 660, fill the code with an empty
string, `12` or `123456`. Leave with Shift+Tab and return with
Tab. Include Option on macOS WebKit. Compare the group and 6 px
outside it. All 12 pairs in Chrome 159 and WebKit 26.5, English
and Chinese, are identical. The active slot stays at 0, 2 or 5.
The native input receives focus but its opacity is zero.
In Chrome forced colors the largest channel change is 1 of 255.

## Decision for this version

Draw a 2 px outline on the existing root during `:focus-within`.
Offset it by 4 px to leave a 2 px gap around each slot ring.
Use `--dxui-focus` with `--foreground` as a fallback. Keep the
position and validation indicators independent of focus. Preserve
the native input, hit area, single tab stop and caller overrides
in both the crate and the CLI template. No new state, script or
dependency is needed.

Leave 6 px of space for the outline in a standalone example. Supply
the same focus classes for published 0.11.0 users until the crate
and source example checks pass without them.

## Acceptance

Verify Tab entry, exit and return with all three values, the active
slot, filtering, deletion, label and pointer activation. Check the
bare component with scoped CSS, including invalid and disabled
states. Exercise the bilingual preview and both standalone installs
under strict CSP. Require at least 3:1 between the focused outline
and the same pixels before focus on all four sides across themes.
Check forced colors, narrow screens, double text, RTL and Touch.
Measure scoped CSS and the optimized site against the baseline.
