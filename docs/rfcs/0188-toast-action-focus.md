# RFC 0188: Toast action focus

- Baseline `ec13e0d2`, Dioxus 0.7.10
- Work in [M333](../../TODOs.md#m333-toast-action-focus)

## Evidence

On the Toast page, select Touch, press Enter on Archive message
and Tab to Undo. In Chromium 149 forced colors at 320 × 568, the
existing 1 px border changes color. There is no outline or shadow
at either ordinary or double text size. Both Toast buttons suppress
the native outline and use the theme ring. The demos use a ghost
Button for the translated Close label on 0.11.0.

In Acid at 320 × 375, both controls in the archive example pass all
nine Touch points at both text sizes in Chrome and WebKit. Keep the
target geometry from [RFC 0159](0159-toast-targets-and-focus.md).

## Decision for this version

Use a forced-color outline on both native buttons. Respect the
existing focus token and fall back to the foreground of the popover
surface. Honor both motion preferences. Keep the crate and template
in sync without adding a Button dependency. Preserve class overrides,
the public API, live regions, timer and app-owned focus return.

Keep the translated close buttons in both examples and exercise
the default ToastClose separately. Include the focus styles needed
by a user copying the examples onto the published 0.11.0 release.

## Acceptance

Use Tab to reach Undo and Close, then dismiss with the keyboard.
Check pause while focused, the dismissal reason, focus return on
manual dismissal and outside focus on timeout. Cover both languages,
Touch, narrow layouts, double text, forced colors and all presets.
Check scoped CSS, both installation modes, hydration, strict CSP
and the optimized Pages build. Record actual size changes and results.
