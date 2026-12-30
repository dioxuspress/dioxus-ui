# RFC 0189: Sonner action focus

- Baseline `471b93b8`, Dioxus 0.7.10
- Work in [M334](../../TODOs.md#m334-sonner-action-focus)

## Evidence

At 320 × 568 in Touch, press Enter on Error and Tab to Dismiss.
Chromium 149 shows no outline or shadow in forced colors. Space
removes the focused button. At 320 × 375, Chrome 159 and WebKit
26.5 also lose focus to the body on Start deploy, Simulate failure,
Retry and Mark succeeded. Both text sizes reproduce the loss.

The empty fixed region takes the bottom 32 px of the page. With
44 px of padding on the parent, the top center viewport starts
at x = 44 in LTR and −44 in RTL. In a Touch fixture at ordinary
text size, the rounded SonnerClose misses at least one of nine
points in 28 of 33 presets in both Chromium and WebKit. Retry
passes in all 33.

## Decision for this version

Keep the timer, queue, live regions and public API. Share the
focus styles between the two native buttons in the crate and CLI
template. Keep the square Touch target inside the rounded icon,
anchor centered stacks on narrow screens and pass clicks through
empty space. Preserve scrolling and class overrides.

Let each demo choose where focus goes. On manual dismissal return
to the opener. In the deployment example, Start and Retry enable
Mark succeeded and Simulate failure. Focus the first enabled
outcome. After either outcome, Start deploy is enabled again and
Tab from there reaches the notification actions. Do not move focus
on mount, language change or timeout.

## Acceptance

Test keyboard navigation from the opener, both motion preferences,
forced colors, Touch corners, both writing directions, narrow layouts
and double text. Check a paused countdown and outside focus on expiry.
Measure focus contrast across all presets. Verify scoped CSS without
example styles and both installation modes with bilingual examples,
including 0.11.0. Check hydration, strict CSP and optimized Pages.
