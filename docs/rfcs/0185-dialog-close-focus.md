# RFC 0185: Dialog close focus and layout

- Baseline `7d3155e3`, Dioxus 0.7.10
- Work in [M330](../../TODOs.md#m330-dialog-close-focus)

## Evidence

Open Rename project with Enter. Tab from the field to Save and
then Close. In Chromium 149 forced colors, Close has no outline
or shadow and stays at 70% opacity. At the default density the
target measures 9.77 × 24 px.

At 320 × 568 with Touch and 200% text, Close covers the last 30 px
of the Chinese title. In Share preview it covers part of the Public
badge. The English rename panel extends 23 px beyond each end of
the viewport. At 100% text Chrome and WebKit both miss all four
corners of each 44 px target in the Acid theme.

## Decision for this version

Give the header and a direct Close button separate grid cells. Size
the second column from the button so text labels also fit. Preserve
the document order and leave custom headers and dialogs without
Close in control of their layout. Wrap the share header and keep
the URL usable. Restore a visible focus indicator and cap rounding
in Touch. Keep the panel within the viewport and scroll its content.
Check fixed descendants before changing overflow. The Popover inside
Settings uses viewport coordinates.

Retain the existing API, features, focus script, Escape behavior,
motion preferences and source dependencies. No new runtime work
is needed to measure titles or watch for layout changes.

## Acceptance

Exercise all three examples in both languages and directions at
normal and double text sizes. Verify Tab order, focus return, the
share badge, Touch hit testing, both installs, nested layers and
the scoped stylesheet. Record contrast, costs and the browser and
workspace checks here.
