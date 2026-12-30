# RFC 0190: Attachment action focus

- Baseline `f877061c`, Dioxus 0.7.10
- Work in [M335](../../TODOs.md#m335-attachment-action-focus)

## Evidence

At 320 × 568 in Touch, press Enter on Remove report.pdf and Tab
through the next three files to Restore files. Chromium 149
shows neither an outline nor a shadow in forced colors. With
reduced motion the buttons still transition between colors.
Both problems reproduce at ordinary and double text size.

The wide Restore button passes a nine-point hit test. Substitute
a single plus sign in a standalone Touch trigger and at least one
corner misses in 28 of 33 presets in Chromium 149 and WebKit 26.5
at ordinary text size. In the same fixture the existing borderless
Remove button passes with a single character in both directions.

## Decision for this version

Share the keyboard ring, forced-color outline and motion settings
between the two native buttons. Respect both motion preferences on
the row. Reuse the centered Touch target on the bordered trigger.
Preserve the action's existing target, class overrides and public
helpers. Keep deletion, focus order and restoration in the example.
Include styles in the copyable example for users on 0.11.0.

## Acceptance

Exercise a middle, last, first and only removal, then restore.
Inspect the newly focused button before scrolling. Measure ring
contrast on each tinted row and the trigger in all presets.
Check Tab and Shift+Tab, forced colors, reduced motion, both
directions, both languages, narrow screens and double text.
Test the attachment feature alone with scoped CSS and no demo
styles, both installation modes, hydration, CSP and optimized Pages.
