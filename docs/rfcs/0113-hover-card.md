# RFC 0113: Hover Card

- Baseline `5c07eb10`, Dioxus 0.7.10 and published Web recipes 0.11.0
- Work tracked in [M258](../../TODOs.md#m258-hover-card)

## Reproduction

At 320 × 380, focus @dioxus in the Hover Card preview. In Chrome
159 and WebKit 26.5 the right edge reaches 328 px at normal size
and 648 px at 200% text. The Popover width limit brings it to
312 px. At 200% the panel then covers the link itself.

Move the mouse over and off the focused link. After 500 ms the
link still has focus but the card has closed. With a link inside
the panel, Escape sends focus to the body. Escape on the trigger
keeps focus there. Cancelling the key event still closes the
panel. Giving the trigger a custom ID before opening leaves the
fixed panel without top or left coordinates.

## Plan

1. Reuse anchored placement and the available height calculation for
   vertical cards. Wrap long words, allow local scrolling, follow
   size changes and keep class overrides. Preserve the anchor key
   with a custom link ID. Keep keyboard focus through pointer leave
   and return it to the trigger after an internal Escape closes the
   panel. Check cancelled events, composition, outside focus, the
   two delays, Tooltip behavior, strict CSP and generated copies.
2. Translate the profile and give the same information to touch
   users. Keep normal link navigation, including the first tap.
   Exercise both languages at 200% text and both Web installation
   modes with only `hover-card` enabled. Check the optimized site.

## Profile design

Use a short, centered author line with the underlined project
handle and a native disclosure. A tap on the summary expands the
description in the page. Share the text with the floating preview.
Keep a generous target around each control and let them wrap.
Set the project name above the description, left aligned in LTR.
Use the site's sans face, primary ink, muted text, border and
popover surface. Keep the handle readable in either direction.

The link remains an anchor and Hover Card remains optional context.
Native `details` works without a second overlay, timer or component
feature. Revisit the example if the two paths display different
information in `checkHoverCardLanguage`.

## Component checks

Run `cargo test -p dioxus-shadcn --all-features hover_card`. The
baseline failed the width check and wrote two IDs on the link in
SSR. The tests now cover user overrides for width, height, wrapping
and overflow. With `--no-default-features --features hover-card`
the crate builds using the same default attribute helper that
`overlay-root` already includes in the CLI dependency tree.

`checkHoverCardPanel` failed at normal size on the previous Pages
build. Chrome and WebKit now place the panel from x = 8 to 312.
At 200% text in RTL the card stays on one side of the trigger with
a 240-character unbroken word. The height limit uses the larger
side for vertical placement and retains a viewport limit if the
link scrolls off screen. A class override can still change the cap.

With a focused link both browsers kept the panel open for 500 ms
after the pointer left. With only the pointer over the link, the
card was still closed at 260 ms. Crossing into the open card and
returning to the link after 115 ms both kept the card open. Moving
outside both closed it. Escape from an inner link returned focus
to the original link and the card remained hidden 825 ms later.
Moving focus outside kept it on the chosen control.

Calling `blur()` and `focus()` on the link in a single task exposed
another premature close. The old handler requested closure before
the link regained focus and the subsequent open saw a still-open
card. With no related target, check focus again in a microtask.
The test now passes in both engines. Tooltip retains press dismissal
and its original focus and pointer timing.

## Bilingual preview

The old link was about 56 × 17 px. `checkHoverCardLanguage` found
one target where it expected two. The project link and summary
now have separate 44 px targets at normal text size. A keyboard
user can open Project details with Enter or Space. The expanded
text stays visible when switching languages.

At 320 × 380 with 200% text, the first version needed 260 px
inside a 132 px scroll area. Shortening the sentence, setting
12 px padding and tightening the description line height reduced
the content to 126 px in both languages. Larger descriptions
still scroll. The example sets explicit panel bounds for readers
using 0.11.0. The available height beside the trigger and focus
fixes require the development version.

Chrome 159 and WebKit 26.5 each displayed the full text in 48
layouts at 320, 360, 390 and 1024 px, in both directions and
languages, with text at 100%, 150% and 200%. Per engine, 96
simulated taps opened and closed the disclosure. The first tap
on the link navigated in both languages. The test intercepted
the destination locally. Chromium also passed 72 layouts across
36 theme settings and 18 axe scans in light, dark and Nord.

Run `npm run verify:example-installs -- --run hover_card_profile`
and repeat with `--copy`. The local CLI checked English and Chinese
clipboard content. Both Chinese Web apps passed under strict CSP.
The same actions passed for the optimized site's clipboard with
the registry crate and CLI at 0.11.0. At 200% text, each published
app placed the 304 × 128 px panel at (8, 92) below an 88 px link.
Only `hover-card` is enabled.

In an isolated app, compare `dxui init --crate` with `dxui init
--crate --scoped`. Render the Chinese example on the server,
expose the hidden panel and compare computed styles in Chrome
on default and raised surfaces. All 17 elements matched. The
minified stylesheet at gzip level nine went from 16,697 to
4,573 bytes. This measurement covers CSS only.

The optimized site's CSS, WebAssembly and JavaScript together
grew from 1,615,375 to 1,618,155 bytes at gzip level nine.
Across 182 previews the unchanged English body count dropped
from 101 to 100. The control count stayed at 79 because the
handle `@dioxus` is the same in both languages. These counts
include sample data. Browser checks exclude physical touchscreens,
native WebViews, Firefox and screen readers.

## Controlled focus dismissal

On `338be842`, give the profile link a custom ID and place a
second link inside the card. Let the parent ignore the first
request to close and honor the second. Press Escape twice from
the inner link. Both engines kept focus inside on the first
press and returned it to the trigger on the second.

Repeat with a single focus move from the inner link to an outside
button instead of Escape. Both browsers reported two requests,
so the card closed against the parent's decision. The root sees
`focusout` and the anchored panel sees `focusin` for the same
move. M258.3 will use anchored dismissal for a known destination
and keep the root's blur check when focus has no destination.
Count the requests in the Web fixture, check the focus dismissal
option, then repeat the mixed input and Tooltip checks.

Also move focus from the profile link to the summary in one
script while the card is closed. On both engines the card opened
after focus had already moved. Waiting one, two or three frames
between the two calls worked. Check the active element before
sending the open request so the renderer sees the final target.

### Results

In the runtime fixture, count `on_open_change(false)` calls in
`data-close-requests`. Tab from View profile to the next button
produced one request before the fix. Calling `focus()` on that
button in the page produced two. The latter was the failing case.

The card now listens for outside focus as soon as the anchored
script starts. The hover handler leaves moves with a known
destination to that listener. The trigger checks for a lasting
focus change in a microtask. A bare blur still closes the card
if neither the trigger nor the card retains focus or hover.

With a controlled parent, one scripted move now yields one
request. Declining it leaves the card open and the destination
focused. With `focus_outside` disabled it yields zero requests.
Chrome and WebKit agreed. The Tooltip trigger still opens on
focus and closes on press.
