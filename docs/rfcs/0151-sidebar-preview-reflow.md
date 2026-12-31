# RFC 0151: Sidebar preview reflow

- Baseline: `07433995`, Dioxus 0.7.10 and published 0.11.0
- Work: [M296](../../TODOs.md#m296-sidebar-preview-reflow)

## Evidence

On optimized Pages, visit `/components/sidebar?lang=en` in Chrome
159 and WebKit 26.5. At 320 px and 200% text, the right preview
has 204 px inside the border and 492 px of content. The panel
starts 276 px from the preview start. At 1366 px and normal text,
collapse it. The 56 px column contains a 96 px item and the rail
spans the 640 px viewport height. Collapse the left sidebar and
its 56 px column also has a wider item, at 64 px. The mobile
mail panel itself fits at 272 px on a 320 px screen.

At 320 by 560 px, focus the trigger and press Enter or Ctrl+B.
Escape returns focus to the trigger in both engines. Click or
tap instead and WebKit returns to the surrounding tab panel.
The modal records the element focused at opening. In both engines
an Escape dispatched there in the first frame leaves Mail open,
while an Escape with `isComposing` inside the panel closes it.

## Decisions

1. Focus the actual trigger when it opens an off-canvas panel.
   Preserve the previous control on shortcut activation and
   explicit focus moves on close. Reuse the modal Escape handling
   and test a nested overlay before adding the shared layer helper
   to Sidebar. Keep the same props, SSR output and breakpoint.
   Check crate and CLI under strict CSP and document copy updates.
2. The frame, text and absolute rail placement belong to the
   examples. Let the inspector and workspace wrap independently
   and anchor the rail to the right panel. On both sides use
   named icon buttons when collapsed, keeping full labels in
   mobile Mail even after desktop collapse. Show the current
   selection in the workspace and preserve it on language changes.
   Keep the existing theme tokens, type scale and density floors.

## Acceptance

Measure inner bounds, text ranges and rail placement in both
languages at normal and double text, including 320 px, both
sides of 768 px and 1366 px. Inspect active and disabled states,
focus return, scroll unlock, shortcuts, pointer and keyboard use.
Use Button Group alignment as a passing control for visually
hidden names. Run `npm run verify:csp`, `npm run verify:site` and
both `npm run verify:example-installs` modes. Repeat with the
published 0.11.0 CLI and crate. Record any interaction differences.
Revisit shared sizing if the same bounds checks still fail after
the examples supply fitting content and a rail containing block.

## Focus and dismissal results

In the preview fixture at 375 by 680 px, open Navigation, then
Filter projects, then press Escape on Only favorites. Chromium
closed both panels. Reuse the overlay order in `layer.rs` for
Sidebar and request that helper only for features that use it.
The modal scope handles Escape from outside the panel, including
the opening frame. The trigger takes focus before opening, so
the scope can restore the actual opener without assuming one
trigger per provider.

Run `npm run verify:csp`. Repeat the fixture with a tap, a click,
Ctrl+B from another button, Escape before autofocus, Escape
during composition and Escape inside the popover. Chrome 159
and WebKit 26.5 passed all six cases under strict CSP. The
shortcut returned focus to the other button. The first nested
Escape returned focus to Filter projects and left Navigation
open. The second returned focus to Toggle navigation. In a
seventh case, explicitly focusing another button before Escape
kept focus on that button in both engines.

`npm run verify:example-installs -- --copy sidebar` and
`./scripts/generated-fixture-smoke.sh` rejected the initial
Rust 2024 let chain under edition 2021. Filtering the mounted
button before focusing it also builds in a standalone 2021
copy on host and Wasm. `npm run verify:delivery` measured
the same 54 extra gzip bytes as M295 for a Button-only app
with all features enabled. The new helper adds no dependency
on another component.

## Example results

At 768 px and 200% text the original left frame needed 681 px
inside a 588 px column. Allowing both columns to wrap fixed
the width but introduced a focus problem. At 768 by 560 px
with Touch, Shift+Tab from the trigger placed Sent behind the
sticky header. Collapsing moved the focused trigger to y = −437.
Constrain Mail to half the available width when both columns
fit and reserve space for the header when focusing buttons.
`npm run verify:site -- --navigation` now checks the element at
the center of each Tab stop in both directions.

The old right panel failed `buttonLabelOverflow` on Inspector
and Accessibility with Touch. The icon trigger, wrapping workspace
and panel now fit in the 204 px frame. The rail stays at the
panel's inner edge and stops at the panel's bottom. The icon
labels in both panels stay available to assistive technology.
The Mail selection closes the mobile dialog and the inspector
shows the selected property. Both retain their selection when
switching between English and Chinese.

Repeat at 320, 767, 768 and 1366 px with both text sizes, all
three densities, both languages, both panels and both states.
Chrome 159 and WebKit 26.5 passed 192 layouts each. The keyboard
checks also ran with transitions enabled. Use Option+Tab on macOS
WebKit. The English page passed contrast and axe checks with all
33 theme presets in Chromium. Native WebViews and screen readers
were not exercised.

## Installation and CSS

Run `npm run verify:example-installs -- --run sidebar_collapsible sidebar_right_rail`
and repeat with `--copy`. Both local modes checked both clipboard
languages. All four Chinese apps passed under strict CSP in
Chromium 149 and WebKit 26.5. With the 0.11.0 CLI and crate,
all eight apps across both languages passed the layout, shortcut
and keyboard checks. After a pointer click and Escape, WebKit
missed the trigger on both 0.11.0 installation paths. The new
source copy and crate restored focus after both click and tap.

Use the local CLI on the Chinese apps and compare both desktop
states in 206 and 700 px columns in LTR and RTL, with forced
colors on and off. The three scans produced matching computed
styles. Removing `sidebar.rs` from the scoped scan changed both
layouts. The source copies include `layer.rs` and no other UI
component. Sizes are CSS bytes at gzip level 9.

| Example | Full scan | Scoped | Source copy |
| --- | ---: | ---: | ---: |
| Mail | 19,587 | 4,847 | 4,838 |
| Inspector | 19,547 | 4,857 | 4,849 |

### Touch and focus return

Check the center, edge midpoints and corners of each Touch control
using `hitGrid`. At 100% text the 44 px square trigger missed
three corners on both sides. Across the three widths (320, 768
and 1366 px), two languages, two text sizes and both states,
22 of 176 control measurements missed at least one point in
each engine. Giving each example trigger an absolutely positioned
`::after` inside its border kept the rounded appearance. All
1,584 points per engine hit their targets, including after
collapse. The sizing and pseudo-elements of custom triggers
remain under application control.

In the Chinese preview at 320 by 600 px, tap the Mail trigger,
then the backdrop at (308, 250). Both engines focused the outer
`tabpanel` before the click closed Mail. Escape and selecting
Drafts returned focus to the trigger. Canceling the backdrop's
`mousedown` default also returned focus after three consecutive
taps per browser. Keep the click handler and the modal scope's
respect for deliberate focus changes. Test this fix with a focusable
ancestor in the shared fixture, the site and both install modes.

On the optimized site, open Mail by click, tap, Enter or Ctrl+B
from the inspector trigger. At `06947b8b` a backdrop press sent
focus to the tab panel in all four cases in both engines. With
the fix, the shortcut returned focus to the inspector trigger
and the other three paths returned it to Mail. Each browser
also passed 27 taps across the two triggers, including corners.
The strict CSP fixture preserved an explicit move to a different
control.

Give `#main` a `tabindex` of `-1` in the standalone Chinese app.
Open by click, tap or Enter and dismiss on the backdrop. With
0.11.0, both the source copy and the crate left focus on `#main`
in Chrome 159 and WebKit 26.5. Both local installs returned focus
to the trigger in all 12 cases under strict CSP.

For the whole site, gzip the JS, Wasm and CSS referenced by
`index.html` at level 9. The sum went from 1,747,432 bytes in
M295 to 1,752,331 bytes in M296 (+4,899). This includes both
localized demos and their embedded source.

## Inner clipping survey

Repeat the [label survey](0150-button-label-reflow.md#additional-label-survey)
at 320 px and 200% text across 102 component pages in both
languages. Both engines found zero overhangs among 1,479 visible
text buttons. Button Group's three alignment controls retained
their names in icon mode.

Also compare the edges of enabled buttons and inputs with the
preview bounds. At normal size all four examples below fit.
With double text, both browsers report these maximum overhangs
in the English previews.

| Example | Affected control | Pixels outside preview |
| --- | --- | ---: |
| Hero showcase | Browse Components | 68 |
| Hero split | Start building | 84 |
| Hero sign-in | Email, Password and Continue | 69 |
| Dock | Profile | 59 of 68 |

Carousel also has a clipped track. Its visible controls fit
and the other slides belong outside the frame. Keep that case
as a control when checking for unintended clipping.
