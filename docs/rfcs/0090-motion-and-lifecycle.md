# RFC 0090: Motion and Component Lifecycle

- Status: Proposed
- Created: 2026-12-26
- Baseline: `v0.10.1`, Dioxus 0.7.10
- Work: [M228.1](../../TODOs.md#m228-interaction-correctness) and [M233](../../TODOs.md#m233-motion)

## Evidence and scope

An isolated Dioxus Web settings screen exercised Button, Badge, Card, Switch
and Dialog with CSS transitions. In Chromium, Escape restored focus, the off
switch stopped motion, and 320, 390, 768 and 1024 px layouts fit. Dialog used
a 200 ms entrance and 135 ms exit. This establishes feasibility for one Web
prototype. WebKit, native WebViews and interrupted interactions need their
own tests before rollout.

There is already a lifecycle defect. In a fresh browser session, count
2500 ms intervals on the site, navigate from TextRotate to Button three
times without reloading, then wait 2900 ms. Three timers still fired with
no rotating element mounted, even with reduced motion requested.
[TextRotate](../../crates/dioxus-shadcn/src/text_rotate.rs) waits for another
message indefinitely. Dropping [Script](../../crates/dioxus-shadcn/src/script.rs)
detaches callbacks while the JS loop can continue. A `finally` block only
helps when the loop ends.

## 1. Own the lifetime of ongoing effects

Give this instance a terminal stop message on scope disposal. Break the
receiver loop and clear the interval and listeners in one idempotent cleanup
path. Use the existing [page script transport](0080-page-scripts-without-eval.md)
for Web and native renderers. Keep the change local until a second user
requires shared cancellation. Do not change how unrelated scripts detach.

| Condition | Timer | Rendered value |
| --- | --- | --- |
| SSR or initial hydration | None | Same deterministic initial item |
| Mounted, visible, automatic, multiple items, positive interval | One | Advance modulo the current count |
| Controlled index, hidden document, hover pause, reduced motion or local off | None | Keep the current item or respect the controlled index immediately |
| Empty or single list | None | Empty or the only item |
| Unmount | None, release listeners and reader | No later callbacks |

React to item, interval and control changes without retaining the first list
length. Resolve a zero interval explicitly as stopped. On resume schedule
one fresh period with no catch-up burst. A user can pause repeating examples
without hovering. A meaningful countdown derives remaining time from the
app clock even if decorative transitions are disabled.

Test a **live positive control** first. Observe one advancing instance, pause
it, resume it and unmount it. Use two simultaneous instances to prove that
disposing one leaves the other running. Check both outstanding handles and
ticks after three route cycles. An unchanged DOM alone cannot prove cleanup.
Reintroducing the missing stop must fail. Exercise the same case in copy
mode and check that no Web path requires `'unsafe-eval'`.

## 2. Enhance existing states with CSS

Motion follows the component's logical state. Callbacks, focus, dismissal
and scroll lock keep their current ordering. Animate only named properties.
Define short CSS duration and easing variables with local fallbacks and a
subtree opt-out, proposed as `data-dxui-motion="off"`. Either the app opting
out or `prefers-reduced-motion: reduce` suppresses nonessential motion,
including autoplay. The local switch cannot override the OS preference.
Keep focus, selection, busy indicators and final positions legible at rest.

| Pilot | Initial timing | Interaction invariant |
| --- | --- | --- |
| Button | 120–150 ms depth and small press offset | No movement when disabled or loading. Layout and click target stay stable. |
| Switch | 180–220 ms thumb movement | `aria-checked` updates immediately and rapid toggles end at the correct edge. |
| Dialog | Backdrop opacity and panel entrance up to 200 ms, exit 135 ms | Modal centering, nested Escape, focus return and scroll restoration work with zero duration. |

[Dialog](../../crates/dioxus-shadcn/src/dialog.rs) already exposes `hidden`
and `data-state`. Prefer CSS `@starting-style` and
[discrete display transitions](https://developer.mozilla.org/en-US/docs/Web/CSS/Reference/Properties/transition-behavior)
where supported. Preserve the centering translation. On close, return focus,
make the closing content inert and exclude it from hit testing and accessibility
immediately. If the browser cannot honor both the hidden state and a visual
exit, hide immediately. Never wait for `transitionend` to unlock the page.
Test open–close–open within one transition, nested layers, unmount, hydration,
a runtime preference change and a browser with the enhancement disabled.

Audit Swap, Carousel, Hover3D, Aura, Skeleton and loading indicators for
reduced motion. Verify that Hover3D's nine overlay zones allow a child link
or button to be activated by pointer and keyboard. The overlay is a risk
identified by inspection, pending an interaction test.

### M233.1 implementation plan on the 0.11 branch

In the M232 settings preview, even with both preferences set, Chromium
reported a 150 ms thumb transition and a running loading spinner. Keep the
fix in the scanned utilities shared by crate and copy users. Read
`--dxui-duration-fast` (135 ms), `--dxui-duration` (200 ms) and
`--dxui-ease` (ease-out) with local fallbacks. Change the raised shadow on
press, keeping the hit rectangle fixed. Focus rings appear immediately.
Verify actual transitions with the Web demo, interrupt them by toggling
state and preferences, and check the terminal thumb edge and busy label.
No provider or additional JavaScript is needed for these CSS properties.

## 3. Decide when a standalone component earns its cost

Try Fade or Slide first as a recipe in two existing screens. Keep a CSS
recipe when it is just styling. If a reusable behavior is demonstrated under
[RFC 0082](0082-blocks-and-block-driven-components.md), specify one component
with its own feature, copy entry, example, motion preference tests and
[delivery comparison](0088-selective-delivery.md). The Button-only build must
remain independent. A recipe that only wraps a class string fails this test.

Scale, Collapse, Reveal, Shimmer, Marquee and NumberFlow are candidates.
Check overlap with Collapsible, Skeleton and Countdown before expanding the
API. Defer spring physics, shared layout transitions, a global frame loop and
gesture dependencies. Reopen that decision for a documented interaction
that CSS cannot express. Compare a working prototype with its static control
for retained bytes, dropped frames, cancellation and keyboard behavior.
Use `npm run verify:motion` (proposed in M233) for the regression cases
and the demand check in the [roadmap](../roadmap.md#motion-demand).
