# RFC 0090: Motion and Component Lifecycle

- Status: Implemented on the development branch. Mobile coverage is incomplete.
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

### M233.2 implementation plan on the 0.11 branch

A small `[hidden]` experiment in Chromium and WebKit kept the layer
painted during a discrete display transition. Use opacity on the backdrop
and panel so nested fixed children keep their viewport and centering.
Set `inert` immediately on close and remove it on open. The Dioxus 0.7.10
Web interpreter omits `inert` from its boolean attribute list, so writing
`inert="false"` would still block interaction. Check the server markup and
the hydrated DOM. Test returning focus and tabbing while a child still
paints, interrupt opening and closing, and unmount both layers by navigating.
Only change the shared focus script if a real interaction fails.

### M233.2 results

With two actual Dialogs, one Escape originally dropped the lock count
from two to zero. Suppressing only the duplicate document listener left
the expected one lock. Pressing Tab then escaped the parent because the
closing child still had client rectangles. The fallback listener now
handles keys outside its scope, and the tab loop skips hidden or inert
subtrees. Closed panels also carry `aria-hidden` during the painted exit.
No callback depends on the animation clock.

| Local run | Observed result |
| --- | --- |
| Chromium 149 and Playwright WebKit 26.5 | Both opacity transitions, interrupted reopen, zero duration, local and system cancellation, immediate fallback, nested Tab and Escape including blur, route unmount and restored padding passed. |
| Chromium fullstack | Three matching SSR responses, 135 generated ID references. The closed panel hydrated inert, opened, took focus and returned it on Escape. |
| macOS 27.3 Desktop WebView | All ten in-app scenarios passed including Dialog inertness, scroll release, local opt-out and focus return on reopen. The test isolates the header from the independent system theme example. |
| iOS 27.0 Simulator | Built and launched on iPhone 17. The crash report recorded `UIApplicationEvaluateRuntimeIssueForNoSceneLifecycleAdoption` before the self-test. No older runtime was installed. See the [native check](../components/runtime-desktop-mobile-verification.md). |
| Android | No emulator executable or local AVD. No interaction result. |

### M233.3 audit plan on the 0.11 branch

Exercise a real button under Hover3D by keyboard and pointer first. If
the two paths differ, measure the wrapper for tilt without placing
anything over the child. Test each loader and all three Swap effects,
Carousel, static Aura and a controlled countdown on a separate Web route.
Count running animations before reduction, after each opt-out and after
navigation. Reuse the TextRotate timer and listener probes in both
installation modes. The audit includes the loading pulse on Sonner.

The first Enter advanced the timer to one minute. A pointer click left
it there and `elementFromPoint` returned a transparent zone span. Instead,
let events bubble from the original child. Divide the mounted wrapper's
client rect into thirds and coalesce moves during a pending measurement.
Discard the pending point on leave or cancel and never start tilt for
touch. A failed measurement leaves the control usable. Suppress transforms
and shine when motion is off. No additional script or dependency is needed.

### M233.3 results

The first run counted 13 CSS animations among Skeleton, Spinner, all six
Loading variants and the Sonner loading dot with reduced motion enabled.
Chromium and WebKit now report 13 normally and zero under either preference.
After leaving the route all 13 previous animation handles are idle. Busy
labels and visible text remain. The same button advances the supplied
Countdown value by keyboard, mouse and touch. Opposite corners produce
opposite tilts. The touch check uses a 320 px viewport.

Swap and Carousel now switch immediately under either preference. Neither
owns an autoplay clock. Aura was already static and passed without a code
change. TextRotate passed the separate live timer, listener and disposal
checks in both a crate build and a generated project. Rerun
`npm run verify:controls` and `npm run verify:motion` together.

The M233.3 paired `npm run verify:delivery` run used the same toolchain
as [M231](0088-selective-delivery.md). Both links agreed in all ten apps.

| Button only, WASM + JS gzip bytes | M231.5 | M232.3 | M233.3 | Motion delta |
| --- | ---: | ---: | ---: | ---: |
| Crate | 210833 | 211106 | 211227 | +121 |
| Copy | 210143 | 210524 | 210652 | +128 |

Both Button builds kept 12763 gzip bytes of JS. The copied six files
totaled 125757 source bytes. The real app in `verify:scoped-css` grew
from 4818 to 4969 gzip bytes of CSS. The isolated delivery scan measured
4418 bytes for Button. Enabling all 102 features added 48 bytes to Button
code and enabling an unused Dialog added 53. Rendering Swap added 2517
and rendering Dialog added 30974. The clickable Button still costs 35633
bytes over a clickable native button. None of these builds added a motion
runtime.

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
Use `npm run verify:motion` for the regression cases
and the demand check in the [roadmap](../roadmap.md#motion-demand).

### M233.4 experiment on the 0.11 branch

Try the same entrance-only Fade on the feedback receipt and the selected
member status in the component site. Keep the existing `role="status"`
nodes and event handlers. Require immediate keyboard feedback, focus
retention, removal during entry, a second selection and live preference
changes. Compare the same two screens without the classes in fresh
release links. Search issues and check whether either screen needs
shared coordination beyond a class string.

### Fade decision

Keep the Fade recipe in [feedback](../../site/src/examples/textarea_form.rs)
and [member selection](../../site/src/examples/table_status.rs). Add the
following utilities to an element as it appears. The fade lasts 135 ms
by default. An engine that ignores `@starting-style` shows the text at once.

```rust
rsx! {
  p {
    class: "transition-opacity duration-[var(--dxui-duration-fast,135ms)] ease-[var(--dxui-ease,ease-out)] starting:opacity-0 motion-reduce:transition-none in-[[data-dxui-motion=off]]:transition-none",
    role: "status",
    "Changes saved"
  }
}
```

Before the change the browser found no opacity transition. Under strict
CSP, keyboard submission now exposes the receipt immediately and preserves
button focus. Editing the draft cancels the transition when the receipt
unmounts. Under local opt-out a new receipt appears fully opaque. In the
table, another selection updates the existing status during its entrance.
Switching the OS preference cancels the fade and leaves that member visible.
Both examples built independently in crate and copy modes.

| Isolated two-screen app | Static | Fade | Difference |
| --- | ---: | ---: | ---: |
| Optimized WASM, gzip bytes | 218240 | 218285 | +45 |
| Bundled JS, gzip bytes | 12763 | 12763 | 0 |
| Scoped CSS, minified gzip bytes | 5747 | 5776 | +29 |

For the paired comparison, render `TextareaFormDemo` and `TableStatusDemo`
in one Web app with `textarea`, `button`, `label`, `table`, `avatar` and
`badge` enabled. Remove the six utilities from both messages for the
static control. Both links of each build agreed with the release settings
from [RFC 0088](0088-selective-delivery.md). Scan those two example files,
the six component modules and density with automatic scanning off. The
full site already used the utilities and its generated sheet was unchanged.

On the local Chromium feedback page, alternate ten entries per condition
and sample 14 frame intervals after each submit. All ten enabled entries
had a live fade. Median intervals were 8.3 ms in both sets. The maximum
was 9.4 ms with Fade and 9.3 ms without. Neither set had a gap over 1.5
times its median. This short headless sample cannot establish device frame
rates.

The [issue search](../roadmap.md#motion-demand) returned zero matches
among two issues on 2026-12-26. Neither screen shares event handling or
lifetime management. A standalone component would only wrap the class
string. Reopen the proposal when the demand query matches an interaction
or a second consumer needs the same cancellation logic. Keep the CSS
implementation until a measured case requires another runtime.
