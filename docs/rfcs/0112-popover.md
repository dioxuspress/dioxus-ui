# RFC 0112: Popover

- Baseline `b9fa32cd`, Dioxus 0.7.10 and published Web recipes 0.11.0
- Work tracked in [M257](../../TODOs.md#m257-popover)

## Reproduction

Open each Popover preview at 320 × 380 with Touch density. In
Chrome 159 and WebKit 26.5 the panels fit at normal text size.
At 200% the right edges are at 584 and 520 px. The filter panel
ends at y = 467. Applying viewport bounds, wrapping and scrolling
in the browser moves both right edges to 312 and the filter bottom
to 372. The latter needs 497 px of content inside 362 px.

Focus Width and press Escape. Both browsers report the body after
the panel closes. Editing Width only changes the input. The filter
summary changes before Apply. Neither preview changes language.

## Plan

1. Keep the 8 px placement inset in the Popover classes. Allow
   overrides. Restore focus to a real trigger when closing from
   inside, without moving focus on open, on outside interaction or
   when a controlled parent keeps the panel open. Check a virtual
   rectangle, composition, Tab, resizing and both writing directions.
   Use the existing anchored script and teardown. Test the crate,
   CLI template, generated copies, strict CSP and hydration.
2. Give the examples useful results, in English and Chinese. Keep
   local state through language changes. Check the clipboard on
   both Web installation paths with the current and released code.
   Compare scoped CSS and the optimized site, including WebKit.

## Preview design

Show a strip of typeset lines with a width guide and a tabular
percentage. Keep the edit control beside the reading. Accept only
whole percentages from 1 through 100. Keep the last valid reading
during incomplete input and explain the allowed range in the panel.

Pair the filter button and its count with a short list of named
records. Align statuses at the inline end. Stage checkbox changes
and Reset until Apply. Dismissing the panel discards edits. An
empty selection shows every row.

Use the site's sans face and semantic background, foreground, muted,
primary and border colors. Keep the blueprints and rows legible
on narrow screens with Touch enabled and long translated labels.

## Trigger IDs and changes while open

In a Web application with only `popover` enabled, set
`PopoverTrigger { id: "mytrigger", "Custom" }` and include a field in
the content. Both browsers leave `data-side` unset and lose focus on
Escape. The placement script looks up the generated trigger ID. Keep
the user's ID and provide the generated key separately when overridden.
If the caller also specifies a content ID, accept the matching explicit
`aria-controls` once in SSR. Exercise the pair in the Web fixture.

With viewport bounds alone, changing the open title to a longer
description moved the bottom edge to 394 px in a 380 px viewport
on both browsers. Reuse the resize observer for open Popover panels.

## Component checks

Before the change, `popover_content_bounds_allow_user_overrides`
failed on the missing maximum width and `checkPopoverPanel` on
the inactive trigger. With custom IDs the SSR test failed on
the missing anchor key. Run `cargo test -p dioxus-shadcn --all-features popover`,
`npm run verify:csp` and the site navigation check with
`--webkit-search`. The fixture now uses a custom button ID and
an explicit content ID. The unmodified trigger keeps its original
markup.

Both browser engines placed the custom panel below the button
and returned focus on Escape. The rectangle test moved the open
panel from x = 20 to 140 at y = 119 without a trigger. Escape
left focus in the field while the controlled parent kept the
panel open. An outside button press and a press on the page
background both closed it without refocusing the trigger.

In the two site examples, Tab and Shift+Tab move between the
trigger and first control. Escape during composition or after
`preventDefault` keeps the panel open. The long title test now
places the panel from y = 8 to 188. The last control fits after
scrolling in RTL at 200% text. Both examples pass the Touch
target checks.

## Bilingual previews

The previous checkbox centers were 26 px apart. Chrome and WebKit
each missed all three lower test points on the first two checkboxes.
Each label now wraps its checkbox in a row with a minimum height of
44 px at normal text size. The nine points on each checkbox now
reach the right control. While editing, Reset clears the draft and
the result list stays unchanged until Apply.

The first width panel covered the column. Prefer the top edge of
the button so the guide stays visible while typing. In WebKit at
200% text the longer hint left just 68% of the input visible.
Keep the range and validation message in the same space. Chrome
and WebKit each passed 96 layouts across two directions, two
languages, three text sizes and four viewport widths. The guide
measures half its full width at 50%. Invalid values leave the
last valid width intact.

The two examples set maximum dimensions and overflow explicitly
so they also fit with the 0.11.0 components. The source panel
and its imports still come from the rendered example files.

For the width example select `popover`, `button`, `input` and
`label`. The filter uses `popover`, `badge`, `button`, `checkbox`
and `label`. Both keep default features off. On the first M257
build the four Chinese Web apps passed the example actions under
strict CSP using the registry crate and CLI at 0.11.0. These
checks cover the examples. The component changes require the
development version.

Compare `dxui init --crate` with `dxui init --crate --scoped`
on each isolated example with Touch. Expose the panel in the
server markup and compare computed styles in Chrome on default
and raised surfaces. Minify the CSS and gzip at level nine.

| Example | Broad scan | Scoped scan | Matching elements |
| --- | ---: | ---: | ---: |
| Column width | 16,618 B | 5,856 B | 16 |
| Campaigns | 16,550 B | 6,416 B | 24 |

## Mixed keyboard and pointer input

In the M257 filter example, activate Reset and Apply by keyboard
to check the draft and the applied rows. Then repeat by mouse in
WebKit 26.5. Clicking Reset and pressing Escape leaves focus on the
preview tab panel. In Chrome 159 focus returns to Filter.

Focus a checkbox with the keyboard before clicking Reset. WebKit
moves focus to the ancestor tab panel between the press and the
click. The outside focus handler dismisses the panel. The click
lands on the page. This also prevents Apply from saving changes.

M257.3 should keep this intermediate focus change from closing the
panel. Verify Reset and Apply on the same element by mouse after
keyboard use, Escape after Reset, an ordinary click outside, and
focus moving to the ancestor without a press. Keep the existing
behavior for virtual rectangles and other overlays.

### Pointer results

Run `checkPopoverPointer` from `scripts/site-verify.mjs`. The first
optimized build passed in Chromium. WebKit saw a hidden panel
immediately after Reset. During the intervening focus event the
panel matched `:active` for both mouse and simulated touch.
Ignoring that ancestor focus event in a browser experiment let
the original click reach Reset and cleared all three checkboxes.

The shared script now ignores the ancestor event only during a
press inside Popover. If WebKit leaves focus on that ancestor,
Escape and Apply restore focus to the trigger. An ordinary
focus change to the same ancestor still closes the panel. The
change also ships in the `anchored_overlay.rs` source template.

Chrome 159 and WebKit 26.5 each passed 12 combinations of mouse
and simulated touch with and without keyboard selection at 320,
390 and 1024 px. The test resets and dismisses the draft, then
applies just Paused. A separate check confirms that an outside
press and programmatic focus on the tab panel both close without
moving focus to the trigger.

## Site measurements

On the final optimized build the Popover previews passed 144 Touch
layouts across 36 theme settings and two languages. With light, dark
and Nord, 24 axe scans included the input error and open filters.
The site CSS, WebAssembly and JavaScript together grew from
1,609,867 to 1,615,375 bytes at gzip level nine (+0.34%).

In the survey of 182 previews, the count with unchanged English
body text fell from 103 to 101. The count with unchanged English
control text fell from 81 to 79. Both counts include sample data.

Repeat `npm run verify:example-installs -- --run popover_basic popover_filter`
with and without `--copy`. Both local runs checked the English and
Chinese clipboard content and ran the two Chinese Web apps under
strict CSP. The final site clipboard also passed a separate run
with 0.11.0 from the registry on both installation paths.

These browser checks do not cover physical touchscreens, native
WebViews, screen readers or Firefox.
