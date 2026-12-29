# RFC 0152: Hero and Dock preview reflow

- Baseline: `9eee64ad`, Dioxus 0.7.10 and published 0.11.0
- Work: [M297](../../TODOs.md#m297-hero-and-dock-preview-reflow)

## Evidence

On the optimized site at 320 by 560 px, open `/components/hero?lang=en`
and `/components/dock?lang=en`. Set the root font size to 200%.
Chrome 159 and WebKit 26.5 reproduced the
[clipped controls](0151-sidebar-preview-reflow.md#inner-clipping-survey).
The three Hero grids exceed their columns by 116, 149 and 167 px.
At normal text the split example still puts a 72 px label inside
55 px. The phone frame gives four Dock items 204 px for 264 px
of labels at double text. Scrolling an element into view before
measuring it can hide the initial failure.

In both engines a zero minimum grid track, proportional padding
and wrapping contained the Hero controls. The sign-in labels
still needed room above and below the glyphs. A two-column Dock
gave each target 102 by 128 px. The Carousel track also exceeds
its frame by design. Its visible controls fit.

## Decisions for this version

1. Keep all four labels visible. Use the phone frame width and
   text size to choose two or four columns in the in-flow Dock.
   Keep the current destination on language changes. The fixed
   Dock has different constraints including page clearance for
   the home indicator. Leave its positioning and height alone.
2. Size Hero content from the available column. Let the visual
   and card stack when needed. Replace the inert navigation
   buttons with links styled by `button_class`. Give the form
   native keyboard submission, local feedback and explicit demo
   copy. Do not send, retain in application state or echo a password.
   Keep the dependencies of each example unchanged.

Both experiments used existing public overrides. Revisit shared
styles if the same bounds checks fail on these standalone recipes
with the current crate or CLI after fitting the example content.

## Acceptance

Run `npm run verify:site -- --navigation` and both modes of
`npm run verify:example-installs -- --run`. Measure text and
control bounds before scrolling. Check Tab order, touch targets,
language changes, the active destination and a long email after
submission. Repeat in both engines in English and Chinese with
normal and double text, narrow and desktop widths and supported
densities. Compare both installation paths with 0.11.0.

## Phone Dock results

With the old Pages build, `checkPhoneDock` reported Profile
outside the frame before the first focus move. With the in-flow
grid, all four buttons fit in one row at 320 px with normal
text. At double text the frame has two rows of two. The selected
item and status use the same index when the language changes.

At 320, 375, 480, 767, 768 and 1366 px with both text sizes,
both languages and both writing directions, Chrome 159 and
WebKit 26.5 each passed 48 layouts, 1,728 points from `hitGrid`
and 192 center taps. Tab and Enter reached Profile. The English
page passed the 33 preset contrast and axe checks in Chromium.

Run `npm run verify:example-installs -- --run dock_phone` and
repeat with `--copy`. Both modes verified both clipboard
languages. Both Chinese apps passed the narrow layout and
keyboard checks in Chromium 149 and WebKit 26.5 under strict CSP.

Use the local CLI to compare the two selections in 206 and
700 px columns in LTR and RTL, with forced colors on and off.
The full scan, scoped scan and source copy produced the same
computed styles at 19,334, 4,136 and 3,971 CSS bytes respectively
at gzip level 9. Omitting `dock.rs` from the scoped scan changed
both the layout and colors. The source copy added no other
component.

With the published 0.11.0 CLI and crate, all four combinations
of language and installation mode also passed in both browsers.

## Focus in the sign-in preview

On the first reflow build, set Touch and 200% text. At 320 by
560 px in WebKit, focus Continue and press Shift+Option+Tab
twice. Email has focus but its center is under the header.
Clicking Continue with an invalid address also triggers this
failure. Native focus sees a field inside the viewport.

Wait two frames after each focus move. Compare 320 and 768 px
widths at heights of 480, 560, 600, 680, 760 and 900 px.
Start from each end, from the centered button and from a
failed submission. WebKit missed the center 15 times in
192 checks. A smaller form gap and larger scroll margin
still failed in short windows. Disabling the sticky header on
form focus passed but removed access to navigation while
editing. Moving only the obscured field below the header
after native focus also passed. Use that correction in site
previews only and verify the header still sticks. Leave the
standalone recipes free of site scripting.

On the optimized site, the correction reads the field position
after native focus settles. It scrolls only if the header covers
the top of the field, leaving 4 px for its focus ring. All 192
WebKit checks passed with the header still sticky. The site
navigation gate repeats reverse Tab and the invalid submission.
The three examples retain the same feature lists in both modes.

## Hero results

At 320, 375, 767, 768, 1024 and 1366 px with both text sizes,
both languages and all three densities, Chrome 159 and WebKit
26.5 each passed 216 layouts. In Touch mode each passed
1,512 hit probes and 192 Tab or reverse Tab moves. The English
Hero page passed the 33 preset contrast and axe checks in
Chromium. At 320 px with double text, the Chinese card title
originally left its fourth character alone on a line. The
smaller title fits on one line in both engines.

Open each localized destination on the Pages build. Browse
components lands on the focused catalog heading in both
languages. The other actions open installation and theming.
Submit an invalid email or leave the password empty. Native
validation returns focus to the invalid field. Try a long valid
address and a made-up password. A tap or Enter updates the
status without sending a request. Editing either field clears
the message. Changing languages keeps the submitted email and
translates the status. Keep the live region mounted even when
empty so it exists before the first update.

Run `npm run verify:example-installs -- --run hero_showcase hero_split hero_auth`
and repeat with `--copy`. The showcase and split recipes use
`button_class` for navigation. Neither adds a router or a link
component. Compare the Chinese examples at 206 and 700 px in
both directions, with forced colors on and off. The three scans
produce matching computed styles. Dropping `hero.rs` from the
scoped scan changes the layout in every example. The table
shows CSS bytes at gzip level 9.

| Example | Full scan | Scoped | Source copy |
| --- | ---: | ---: | ---: |
| Showcase | 19,405 | 5,836 | 5,785 |
| Split | 19,472 | 6,619 | 6,540 |
| Sign-in | 19,433 | 6,899 | 6,761 |

For the entire Pages build, the JS, Wasm and CSS referenced
by `index.html` grew from 1,752,331 to 1,756,000 bytes at gzip
level 9. The 3,669 bytes include both languages and embedded
source. No changes were needed to the shared crate or templates.

Both local modes checked both clipboard languages. The six
Chinese apps and all 12 published 0.11.0 apps (three examples,
two languages and two modes) passed in Chromium 149 and WebKit
26.5 under strict CSP. When repeating a release check with a
shared Cargo target, use unique package names. Two temporary
roots with the same name produced Wasm with the previous
sign-in example even though the copied source had changed.
Check the initial email and title size in the rendered app.

`npm run verify:site` covered 117 routes, 182 examples and
33 presets on seven pages before the focus correction, catalog
link and title adjustment. The final Pages build passed
`verify:site-pages`, `verify:site -- --navigation --webkit-search`,
the two component preset checks and the layout and focus tests
above. Native WebViews and screen readers were not exercised.

## Follow-up survey

At 320 px and double text, inspect 364 previews on 102 component
pages across both languages. In Chrome 159 and WebKit 26.5,
1,804 visible links, enabled controls and other elements with
`tabindex="0"` were measured per engine. No Hero or Dock control
extended outside the preview. Calendar, Code Tabs, Stat and
table content use horizontal scrolling. Carousel clips other
slides while keeping the controls in bounds.

The Attachment list also scrolls, but removing the focused
item leaves focus on `body`. Its gallery and the Marker examples
clip long text within individual elements. Check the behavior
of the actions and names before changing those defaults.
