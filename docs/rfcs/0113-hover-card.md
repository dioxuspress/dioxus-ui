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
