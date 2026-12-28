# RFC 0126: Hover 3D reflow and motion

- Baseline `d58630b0`, Dioxus 0.7.10 and published 0.11.0
- Work tracked in [M271](../../TODOs.md#m271-hover-3d-reflow-and-motion)

## Reproduction

Open Hover 3D at 320 px in Chrome 159 and WebKit 26.5. Both
examples fit with normal text. Both remain in English on the
Chinese page. Double the root font size. The page needs 441 px.
The two previews need 384 and 239 px in 206 px of space.

In a block at the same text size, the single card with `w-72`
measures 576 px. Limit it to the available 320 px. Three copies of
“Perspective” without spaces need 423 px inside a 222 px paragraph
and the surface clips the text. Allowing breaks inside words
brings the paragraph back to 222 px.

In the site preview those two changes leave just 44 px for the
description, which wraps to 18 lines. Limiting horizontal padding
to 4% around the card and 6% inside gives the text 165 px and
reduces the original description to five lines.

## Decisions for this version

1. Bound the untransformed wrapper in the crate and the CLI copy.
   Allow long words to break. Preserve width and wrapping overrides.
   Keep room around the rotating surface in the host layout so the
   corners can move freely. Keep the existing pointer algorithm if
   the motion checks pass.
2. Show how to find the neutral zone and compare the three angles
   in both languages. Size the comparison from the available space.
   Keep the examples usable with published 0.11.0, which uses a
   mouse grid over the child. Document which motion and child
   interaction guarantees require the development version.

## Acceptance

Exercise SSR, overrides, isolated features, template parity and
generated fixtures. Run the workspace gates and the strict CSP
motion fixture. Check all nine zones, exit, cancellation, touch,
both ways of suppressing motion and interaction with a child.
In both browsers check normal and double text, long words, tilted
bounds, language changes, keyboard access and contrast. Exercise
both installation paths, check optimized Pages and repeat the
component width survey.

## Component results

`cargo test -p dioxus-shadcn --no-default-features --features hover-3d --lib hover_3d::tests`
failed on the missing width limit with the other three tests green.
All four pass with `max-w-full wrap-anywhere` on the wrapper. Consumers
can still choose `max-w-none wrap-normal`. The reference example
now runs with just `hover-3d` enabled.

`npm run verify:motion` passed in Chromium 149 and WebKit 26.5.
The existing handler selected the expected angles and scale in
all nine zones. Leaving the wrapper or cancelling the pointer
reset the tilt. Both motion preferences hid the shine and removed
the transform even over an active corner. The button inside still
worked with the keyboard, mouse and a simulated tap.

As a control, clone the rendered wrapper in `/effects` into a
206 px block. Give the wrapper a 576 px width. Replace the surface
content with “Perspective” repeated five times in 32 px text.
In Chrome 159 and WebKit 26.5 both wrapper and text occupied
206 px. Removing `wrap-anywhere` increased the text width to
804 px. Removing `max-w-full` as well increased the wrapper to
576 px. On the mounted original, 50 synthetic pointer moves
followed immediately by exits left the card level.
