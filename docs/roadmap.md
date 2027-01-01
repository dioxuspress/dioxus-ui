# Roadmap

## After 0.12.0

The [0.12.0 packages and site](release.md#0120-release-plan) share
revision `a8ea651f`. [RFC 0216](rfcs/0216-optimization-plan.md) and the
[release plan](release.md#0130-release-plan) build on Dioxus 0.7.

- M362–M363 verify existing apps upgrading from 0.10 and 0.11.
- M364–M366 address the English boot screen on Chinese links, measure
  startup and take a configured example and theme into both install modes.
- M367–M369 measure the cost of the first component and check motion,
  visual quality, physical devices and assistive technology.
- The [M370 review](rfcs/0216-optimization-plan.md#m3702-release-recommendation)
  recommends 0.13.0 for the changed scoped CLI workflow.
  The revised modals restored focus on both
  [iPhone Safari](rfcs/0216-optimization-plan.md#device-results) and
  [Android Chrome](rfcs/0216-optimization-plan.md#physical-android-chrome).
  [VoiceOver with Safari 27.3](rfcs/0216-optimization-plan.md#m3693-safari-and-voiceover)
  and [NVDA 2025.3.2 with Chrome 159 on Windows 11](rfcs/0216-optimization-plan.md#m3693-chrome-and-nvda)
  covered all five workflows. The Windows tester confirmed the speech
  during six scripted page checks. After the
  [feedback form fix](rfcs/0216-optimization-plan.md#feedback-confirmation),
  both screen readers announced the validation error and all three
  confirmations. The [external feedback criteria](release.md#release-candidate-feedback)
  for 1.0 remain unmet.

Input OTP already supports [middle edits](rfcs/0214-input-otp-filtered-edits.md)
and [click or tap placement](rfcs/0215-input-otp-pointer.md). On iPhone
the numeric keyboard left the field visible. After the
[input style change](rfcs/0216-optimization-plan.md#native-otp-editing-menu),
the tester could paste a code after two taps in ordinary Safari on the
local candidate. On the Redmi K30i 5G, Chrome kept the field in view.
The tester long-pressed the field and pasted the code from the Android
menu. A separate Ctrl+V check preserved all six digits, including the
leading zero.
The 0.13.0 site includes the revised input and modal focus behavior.

## Overlays and motion

[M238 and M239](rfcs/0094-overlay-appearance-and-motion.md) extend the
raised treatment to anchored popups and modal panels. The theme guide
lets readers compare the same draft in a Drawer or Sheet with motion
enabled or disabled.

## Bilingual overlay examples

[M240](rfcs/0095-bilingual-overlay-examples.md) covers the nine Dialog,
AlertDialog, Drawer and Sheet examples. Readers can switch languages
without losing the project name or filters. Both installation modes
include a Web entry that follows the chosen language.

For the baseline, visit all component pages in English, switch to Chinese
and compare the mounted examples by `data-example-module`. All 182 titles
changed. In 143 previews at least one visible control, link, label,
placeholder or accessible label kept the same string containing three
consecutive Latin letters. This count includes identifiers and sample
data. Review the actual strings before treating them as translation gaps.
The M240 build brought that count down to 134. The nine changed previews
match the nine targeted modules. Opening panels and exercising their
controls is a separate part of the [navigation check](quality-gates.md#ci-plan).

## Bilingual data examples

[M241](rfcs/0096-bilingual-data-examples.md) covers the two DataTable,
three Table and three Empty demos. Switch languages after filtering,
selecting, hiding columns or changing pages. The previews keep those
choices. The invoice total and member actions fit at 320 px. The
regional metrics table scrolls independently. All three Empty actions
are local and reversible.

## Bilingual forms and tabs

[M242](rfcs/0097-bilingual-forms-and-tabs.md) covers two Textarea,
three Input and three Tabs demos. The feedback form counts Unicode
scalar values after trimming. The Web email example follows browser
validity and requires a dotted domain. Try changing languages after
entering text, revealing the sample key or switching a tab. The example
repository now describes Atlas and shows the badge and its source.

## Bilingual fields

[M243](rfcs/0098-bilingual-fields.md) covers Field, Label, Validator,
InputGroup and InputOtp. Switch languages while editing a username,
an email address or a partial code. Correct the invalid email to see
the hint change, or clear the component search and immediately type
another query. The six code slots share the width of one native input.

## Bilingual choices

[M244](rfcs/0099-bilingual-choices.md) covers both Checkbox demos, all
three RadioGroup demos and both Switch demos. Change the language while
the checkbox is mixed, a plan is selected or optional channels are off.
The examples keep their state. In Touch, the default radio grid leaves
a 28 px gap between 16 px items. Checkout also reserves room around
Standard and Express. See the [reproduction](rfcs/0099-bilingual-choices.md#checkout-reproduction-and-result)
for existing source copies.

## Bilingual Carousel

[M245](rfcs/0100-bilingual-carousel.md) covers both slide examples.
Select Touch and click the first two dots at 320 px. Each now selects
its own slide. The horizontal example places arrows over the view and
gives the dots their own row. The vertical example loops through keyboard
tips. Both preserve the slide when switching languages or density.
See the [Carousel guide](components/carousel.md#accessibility-notes) for
spacing in published 0.11.0 projects.

## Bilingual Calendar and pickers

[M246](rfcs/0101-bilingual-calendar.md) covers both Calendar grids, both
Date Pickers and both Date Time Pickers. Select Touch at 320 px. The
days narrow to fit seven columns. Try the edges of a day, move across
a month with the keyboard and switch languages. The selection survives
browsing. The wheel keeps the last drag step after release. Short
dialogs scroll internally so Reset and Done stay reachable.

The recipes include the sizing for 0.11.0. The fixes for stale keyboard
requests and drag release require the development calendar or an updated
source copy. Review [the calendar guide](components/calendar.md#accessibility-notes)
before updating a copy.

## Joined controls

[M247](rfcs/0102-joined-controls.md) covers both Join demos and Button
Group. Search for a crate, switch pages, or filter a component category.
Switch language while editing. The submitted results and draft stay
separate. The alignment preview supports undo and redo. Join keeps
adjacent targets separate, and both components place the outside
corners correctly in right-to-left layouts.

## Bilingual Button

[M248](rfcs/0103-bilingual-button.md) shows the Rust variant and size
after each press. The three plus buttons share a count. In the icon
example, add tasks or start a new project. Download exports the current
draft, including unsaved changes. Save changes keeps a snapshot in
the preview until the example unmounts. Switching languages during a
save preserves the project and task count.

## Bilingual Toggle

[M249](rfcs/0104-bilingual-toggle.md) applies formatting and alignment
to preview text and reports selected sizes. Switch languages with
several formats active or clear them all. Try moving across wrapped
rows with the arrow keys. The library keeps short Touch labels
clickable at the rounded corners.

## Theme picker and toolbar

[M250](rfcs/0105-theme-picker-and-toolbar.md) lets the copied theme
picker run on its own. On the site it shares the header's controller.
Try changing the grid, snapping the image and fitting the canvas in
the Toolbar example. Switch languages, undo a change and create a
different one to clear Redo.

## Command input and install palette

[M251](rfcs/0106-command-input-and-install-palette.md) restores native
input focus and scrolls the results inside their list. Search in
English or Chinese, choose an item and change languages. Open the
dialog to copy one component's install command or all three components
for that example. Ctrl or Cmd + K still opens site search outside
editors and modal dialogs.

## Select and Menu

[M252](rfcs/0107-select-and-menu.md) keeps Select choices reachable
on short screens. Try End after a click, change languages with several
options selected, or choose a city in Native Select. The documentation
Menu shows the command for the selected guide even when its group is
closed. Tab and Shift+Tab move between available buttons.

## Combobox

[M253](rfcs/0108-combobox.md) covers framework search and grouped
models in both languages. Try filtering with `y`, highlighting Yew
and clearing the text. The option stays visible and the active ID
still identifies it. The model button supports prefix search while
the framework input keeps native text editing.

## Dropdown

[M254](rfcs/0109-dropdown.md) covers both menu levels, long labels
and right-to-left check marks. In Actions, share Atlas with the team,
pin it and switch languages. Remove and restore the project to check
its settings. In View, move the panel to the right and turn on the
minimap. Press Ctrl+/ with focus on View to toggle the status bar.

## Menubar

[M255](rfcs/0110-menubar.md) keeps Touch triggers inside the bar.
At 320 × 380 with 200% text, the editor wraps to two rows and the
page fits at 320 px. Try adding a line, hiding line numbers with
Ctrl+/ and switching languages. Open Orbit in the workspace and
change Layout to Grid. Reset returns to Atlas in List view.

## Context Menu

[M256](rfcs/0111-context-menu.md) gives both previews a visible
menu button. Right-click the file, create a copy and star the
original. Open the landscape with Shift+F10, change its light and
zoom in. Switch languages to check the file and landscape together.
Both examples use only the `context-menu` feature.

## Popover

[M257](rfcs/0112-popover.md) keeps the panel within an 8 px
viewport inset and follows changes in its size. Resize the column
or filter the campaign list. Compare a live edit with a draft
that takes effect on Apply. Switch languages to check the results.

## Hover Card

[M258](rfcs/0113-hover-card.md) keeps the profile and its link
in view. Hover or focus the link, then try Project details on a
touchscreen. The same bilingual description works without a
second component feature. The first tap on the link navigates.

## Tooltip

[M259](rfcs/0114-tooltip.md) keeps a narrow tooltip clear of its
button and preserves existing descriptions. Try copying the guide
link, changing the borders or using B, I, U and M while a formatting
button has focus. The keycaps stay visible without hover.

## Breadcrumb

[M260](rfcs/0115-breadcrumb.md) gives each trail a name and links
to real parent pages. Switch languages, visit the catalog or follow
the Files link. The paths work in a standalone app. Try a long
file name and increase the text size at 320 px. Check the component
heading as well as the previews.

### M261 baseline

Start with Rating. At 320 px, switch to Chinese and select Touch.
In Chrome 159 and WebKit 26.5 the ten-star row uses 286 px of a
262 px preview. Check the nine hit points for each radio in both
rows. 39 of 135 points miss their intended control. With 200%
root text the document needs 609 px at default density or 629 px
in Touch. Check native keyboard selection, translated score names,
read-only averages and the two independently controlled scores.
Repeat with both installation methods.

## Rating

[M261](rfcs/0116-rating.md) separates Touch targets and keeps the
five- and ten-point ratings independent. Try pressing the bottom
corner of star five, moving to six with ArrowDown and switching
languages. The Web example needs only the `rating` feature.

### M262 baseline

Start with Tree. In Chrome 159 and WebKit 26.5 at 320 px the
32 px main.rs row hits src and components at 21 px above and
below its center. The demo has no density selector. At 200% text
the preview needs 512 px in a 206 px column and the document
reaches 569 px. Setting only `max-width: 100%` on the tree still
leaves the grid that wide. A composing ArrowDown moves focus to
components and cancels the event. Check expansion, selection,
typeahead, long paths and translated names in both Web installs.

## Tree

[M262](rfcs/0117-tree.md) gives Touch rows and arrows separate
targets. Try opening a folder with its arrow, selecting a file with
Space and closing all folders. The path stays visible. Expand all
and press Tab to return to the selected file. The example uses
`tree` and `button`. Installing Tree alone still takes just `tree`.

### M263 baseline

Start with Skeleton. At 320 px and 200% root text, both browsers
report a 562 px document. The profile placeholder needs 416 px in
a 206 px column and the avatar shrinks to zero. The list needs
505 px. The table has its own scroller but eight placeholders
overlap adjacent columns even at normal text size. Check all three
layouts, the English loading names currently shown in Chinese,
reduced motion and motion off, and both standalone installs.

## Skeleton

[M263](rfcs/0118-skeleton.md) fits all 35 shapes within the preview.
Switch the profile from loading to ready, change languages and return
to loading. The profile keeps its height. The other two examples
use only `skeleton`. All three include motion overrides for 0.11.0.
On a muted background, the old fill disappears in all 33 presets.
Use `bg-muted-foreground/20` on 0.11.0 to get the new default.

### M264 baseline

Start with Steps. At 320 px and 200% root text the document reaches
541 px in Chrome 159 and WebKit 26.5. In a 206 px column, checkout,
milestones and onboarding need 484, 277 and 476 px. With normal
text and Touch, Continue grows to 48 px while the clickable stage
labels stay 24 px tall. A hit 21 px above or below the center of
Workspace misses it. Check the steps, actions, current step and
completion text in Chinese, RTL, both orientations and both installs.

In a browser experiment, wrapping the labels reduced the document
width to 320 px but left two previews wider than their columns.
With wrapping actions and the existing vertical orientation, all
three fit. Measure each preview as well as the page.

## Steps

[M264](rfcs/0119-steps.md) keeps four numbers in one row and
shows the current checkout label below them in tight columns.
The milestone descriptions and onboarding buttons stack vertically.
Switch language after choosing a stage. The selection persists
and keyboard focus stays on Back or Next at either end of the list.

### M265 baseline

Start with the shared Calendar wheel. At 320 px and double text
size, select 2027 using ArrowDown in the year column. Chrome 159
and WebKit 26.5 show 2007 through 2013. The year, month and day
centers for October 15, 2026 miss the selection line by 1,072,
208 and 368 px. The minute in DateTimeWheel misses by 880 px.
All eleven columns align at 16 px. The translation assumes 32 px
rows and a 192 px column while both dimensions use rem.

In both browsers a temporary change anchored the stack halfway
down the column and translated it by the fraction of its own height
up to the selected row's center. All eleven columns aligned at both
sizes, with 5 px spacing and with a 152 px column. Test empty lists,
month lengths, swipes and keyboard selection too. Check the page
width separately. The Calendar document still needs 523 px at
double text size. The two previews have 206 px each.

## Wheel selection

[M265](rfcs/0120-wheel-selection.md) centers the selected option in
CalendarWheel, DateTimeWheel and TimePicker using the height of the
rendered stack. Changing the font or spacing keeps the active row
on the selection line. System reduced motion and local motion off
both skip the transition.

### M266 baseline

Fit the month grid and wheel groups on narrow screens with enlarged
text. In a 320 px viewport at double text size, the calendar day
cells shrink to 15.4 px each, and the date wheel preview needs
466 px in 206 px. Text ranges for 23 pairs of adjacent days in
the first grid overlap in both languages and both engines. No pairs
overlap at normal size. Check both Calendar examples, the DateTimePicker
examples and the picker popups. Count collisions between numbers
and verify keyboard focus stays visible as well as measuring document
width. Keep the date and time groups legible and selectable.

## Calendar reflow

[M266](rfcs/0121-calendar-reflow.md) keeps weekday headings and dates
aligned as the grid scrolls. All three dialogs show a full week at
320 px with double text. The wheel groups keep the year, month and
day on one line, with time on a separate line when needed. At double
text the Calendar page width fell from 523 to 320 px and Date Time
Picker from 473 to 320 px.

### M267 baseline

Check the three Chart examples at 320 px. At normal size each fits
in 262 px. At double text, the donut is 384 px wide in 206 px and
the grouped bar chart needs 443 px. In both languages and engines,
bounding the donut and its companion grid alone still leaves a
500 px document. The two data tables need 218 and 443 px. Temporarily
hiding them after constraining the diagrams brings the page back to
320 px. Keep the data available while fixing the layout.

Compare the table values with the tooltips. The grouped bars use
offset coordinates to position each series. Readers should see
month names and units in both languages. Check both keyboard and
touch, changing languages after choosing a month, the labels on
the SVGs and readability of the total inside the donut.

## Chart labels and reflow

[M267](rfcs/0122-charts.md) pairs desktop and mobile values by
month. Each selected reading matches its two rows, including after a
language change. The donut moves its total below the ring when the
center is too small. Both languages now fit 320 px at double text.

### M268 baseline

Check Color Picker and Number Input at 320 px. With normal text,
both fit. At double text in Touch, Color Picker expands the page
to 524 px in Chrome 159 and 526 px in WebKit 26.5. Setting the two
outer grids to `minmax(0, 1fr)` brings the page back to 320 px but
the 206 px preview still needs 241 px. The field for `#2563EB` has
88 px for a value that needs 101 or 106 px. Check the whole hex
value, including the leading hash, and the preset hit areas. Compare
preview with commit, including a short hex value and invalid input.

The English Number Input page needs 484 px at double text. The
cart example fits its 206 px. The reference paragraph about `value`
and `step` needs 452 px in 256 px. Allowing that paragraph to wrap
anywhere brings the document to 320 px in both browsers. Check
the two labels, distinct names for the step buttons, keyboard
bounds and decimal steps. Try switching language mid-edit on both
pages. Keep the published 0.11.0 example installation checks.

## Color and number fields

[M268](rfcs/0123-picker-fields.md) keeps all five field sizes inside
206 px at double text. The two examples now fit on a 320 px screen
and retain state across language changes. Compare the preview with
the applied color, or change quantity and weight to see the total.
The step buttons name their field and the reference lists each key
separately.

### M269 baseline

Open Stat at 320 px in English and Chinese. In Chrome 159 and
WebKit 26.5 the page fits at normal size and grows to 481 px at
double text. The vertical example needs 424 px in a 206 px preview.
Allowing its titles, values and descriptions to wrap brings the
page back to 320 px, but leaves only 76 px for the numbers. Both
`14.2s` and `99.4%` take three lines. Reducing inline padding to
4% and removing the unused column gap leaves 188 px and both fit
on one line. Check the layout both with and without a figure.

Keep horizontal scrolling within the two horizontal groups.
At double text they need 1057 and 964 px in 204 px. Check keyboard
access and visibility of each individual stat. In the actions
example, Enter changes the balance on Add $100. Usage and Withdraw
have no handler. Give those controls local demo behavior and
verify the three examples in both languages and install modes.

## Stat layout and actions

[M269](rfcs/0124-stat.md) bounds each stat to the list width.
Use Tab and the arrow keys to read a horizontal list. A figure
moves under the description when space is tight. The three
examples now support English and Chinese. Open the usage details,
add credits or simulate and undo a payout. The account exists
only in the example.

### M270 baseline

The [Tabs plan](rfcs/0125-tabs.md) used the following measurements.

Open Tabs in Touch at 320 px in Chrome 159 and WebKit 26.5. Both
languages fit at normal text size. With double text, the English
page needs 469 px and the Chinese page needs 337 px. The account
strip needs 412 and 280 px in a 206 px preview. The English
bordered strip needs 290 px. The vertical example fits.

Limit lists to the available width, let their height follow
the triggers, and allow the triggers and their text to wrap.
That brought both pages to 320 px in a CSS trial. Check the
selected indicator, long words, disabled Billing tab and keyboard
order with wrapped rows. Preserve the account draft, password
field and language switch. Check the three examples in both
install modes.

## Tabs reflow

[M270](rfcs/0125-tabs.md) lets horizontal lists wrap. Select Touch
and double the text size. Move from Account to Password with Right.
Press it again to skip Billing and return to Account. The vertical
list keeps its Up and Down keys. Try switching languages with both
drafts filled in.

### M271 baseline

The [Hover 3D plan](rfcs/0126-hover-3d.md) used these measurements.

Open Hover 3D at 320 px in Chrome 159 and WebKit 26.5. The examples
stay in English on the Chinese page. At normal text size both fit.
With double text, the page needs 441 px. The single card preview
needs 384 px and the intensity comparison needs 239 px in 206 px.

In a CSS trial, limiting the width and allowing line breaks made
the page fit, but left 44 px for the first description. It took
18 lines. Capping horizontal padding at 4% around the card and 6%
in the body gave the description 165 px and reduced it to five
lines. Check the tilted surface at each pointer zone, pointer exit,
touch scrolling, reduced motion and the explicit motion opt-out.
Localize both examples and check both installation paths.

## Hover 3D reflow and motion

[M271](rfcs/0126-hover-3d.md) shows the angle of each preset even
when motion is off. Move to the corner of each card, then return to
the center. Switch languages and double the text size. The cards
stack when the comparison gets too narrow for three columns.

### M272 baseline

The [Scroll Area plan](rfcs/0127-scroll-area.md) used these measurements.

Open Scroll Area at 320 px in Chrome 159 and WebKit 26.5. In both
languages the Tags example fits at normal text size. Double the root
font size. The example now needs 384 px in a 206 px preview, taking
the document to 441 px. The title remains in English. The viewport
has no accessible name and the decorative rail starts below it.

Adding `max-w-full` to the root in a CSS trial brought the document
back to 320 px. The list then had 204 px of inner width and no
horizontal overflow. Pressing End scrolled the list by 1,880 px
without moving the document. Check Home, PageDown, focus visibility
and touch scrolling. Preserve deliberate horizontal scrolling in
other layouts. Localize the example, name its viewport, review the
decorative parts and check both installation modes.

## Scroll Area reflow and keyboard focus

[M272](rfcs/0127-scroll-area.md) keeps long lists within the frame.
Press Tab to focus the version list, then End to see the last
entry. Change languages and press Home. The title stays in view.
Both installation modes now need only `scroll-area`. The
[horizontal example](components/scroll-area.md#api-surface)
shows how to scroll wide content with the arrow keys.

### M273 baseline

The [Timeline plan](rfcs/0128-timeline.md) used these measurements.

Open Timeline at 320 px in Chrome 159 and WebKit 26.5. The three
examples fit at normal size but remain in English on the Chinese
page. Double the root text size. The page needs 438 px and the
three previews need 347, 381 and 319 px in 206 px. The first
vertical item in each gives its description zero width after
laying out the date, marker and gaps.

A CSS trial placing dates above descriptions and spanning the
marker across both rows left 169 to 175 px for text. Letting the
horizontal timeline scroll within its own frame brought the page
back to 320 px. Compare that layout with stacking the steps.
Keep dates readable and connectors aligned. Check keyboard and
touch navigation, both writing directions, translated examples
and both installation paths.

## Timeline reflow

[M273](rfcs/0128-timeline.md) aligns dates, dots and icons in
both writing directions. In a list narrower than 24 em, dates
move above the descriptions and horizontal milestones stack.
Switch languages to read the guide releases, map updates and
deployment log. Only the status cards add a Badge.

### M274 baseline

The [Join plan](rfcs/0129-join.md) used these measurements.

Open Join at 320 px with the default density and double the root
font size. The English page needs 437 px in both Chrome 159 and
WebKit 26.5. The Chinese page needs 380 and 379 px respectively.
The first example's English pagination uses 372 px in a 206 px
preview. In the second example the English filter input reports a
`clientWidth` of just 10 px in Chrome and 58 px in WebKit.

Try four 44 px pagination buttons, short arrows with full accessible
names, wrapping package names and stacking each search field over
its action. A CSS trial brought both pages back to 320 px and the
filter to 140 px in Chrome and 188 px in WebKit. Check the shared
edges, focus, target sizes and RTL arrow direction. Preserve the
search, clear action and pagination on language and density changes.
Verify both installation modes with 0.11.0.

## Join reflow and site navigation

[M274](rfcs/0129-join.md) keeps the Pro arrow with its label at
the two header breakpoints. Each Join field stacks above its action
below 15 em. Four page buttons share the available width and the
end arrows follow the writing direction. Try switching languages
and density after paging, entering a draft and filtering a category.
Tab from the search field to the action. The shared Button now
draws a foreground ring and keeps an outline in forced colors.
For 0.11.0 use the [Button focus classes](components/button.md#accessibility-notes).

### M275 baseline

The [Card plan](rfcs/0130-card.md) used these measurements.

Open Card in Chrome 159 and WebKit 26.5 at 320 px. Both languages
fit at normal size. At double text size the page needs 410 px.
The form, variants and media examples use 353, 339 and 305 px
respectively in 206 px previews. Eight of the ten buttons extend
past the right edge. The form input reports a `clientWidth` of
58 px in Chrome and 106 px in WebKit. All three examples stay
in English on the Chinese page. None of the ten buttons has a
handler in the example source.

A CSS trial with single-column tracks, wrapping rows, flexible
padding and buttons that can grow in height fits all three
previews. The input reaches 163 and 182 px. Check whether the
footer and side media also need changes in the component. Try a
local project draft with working actions and bilingual examples
that demonstrate each layout. Check keyboard order, Touch,
overlaid text contrast, both installation modes and 0.11.0.

## Card reflow and contrast

[M275](rfcs/0130-card.md) keeps side media above the body below
24 rem of card width. Footers wrap and text stays opaque over
images and primary surfaces. Save a trimmed draft, edit the name
and restore it. Choose a surface to see its Rust variant. Save
individual prints and check the count across a language change.
State lasts until you leave the page. See the [0.11.0 classes](components/card.md#api-surface)
for existing apps.

### M276 baseline

Start with the shared Button. In Chromium, hover each of the eight
variants on the Button page with the default light and dark colors
and each of the 33 presets. Use reduced motion, wait for the colors
to settle and measure the label against its painted background.
At the default surface, 3 Primary, 7 Secondary, 1 Soft and 21
Destructive combinations scored below 4.5. All 280 combinations
passed with `data-dxui-surface="raised"` on the preview.

Try the raised fill and tint values on the default surface while
retaining visible hover feedback and user overrides. Check forced
colors, disabled and loading controls, both browsers, CLI parity
and the published installation advice. The [Card examples](rfcs/0130-card.md#hover-check)
already keep their filled actions opaque for 0.11.0. Changing a
public Button default also affects other callers and needs separate
regression tests.

Try Button Group at 320 px. In Chrome 159 and WebKit 26.5 the
English page fits at 100% text. At 200% the alignment group needs
346 px and the page needs 411 px. The Chinese page fits but the
preview needs 240 px in Chrome and 239 px in WebKit with only
206 px available. In Touch the Chinese page also grows to 329 px.

Try alignment icons with full accessible names below the width
needed by the three labels. A trial removing horizontal padding
and letting the grid column shrink worked at the default density.
Touch still needed 264 px for three buttons with 88 px minimum
widths. Setting a 44 px minimum for these icons yielded 64, 63
and 63 px. Check real target corners, keyboard focus, RTL edges
and the localized Undo, Redo and Clear actions. Check both install
modes and 0.11.0 before deciding whether the component needs changes.

## Button hover and narrow groups

[M276](rfcs/0131-buttons.md) keeps the filled buttons opaque and
uses the 12% Soft hover tint on both surfaces. Button Group raises
the focused item above its neighbors. The example keeps all three
alignment commands visible at 320 px and double text. See the
[Button](components/button.md#api-surface) and
[Button Group](components/button-group.md#accessibility-notes)
notes for 0.11.0.

### M277 baseline

Open Tags Input at 320 px in either language. The default example
fits at normal size. At 200% text the page measures 368 px in
Chrome 159 and 440 px in WebKit 26.5. The preview has 206 px.
A single `minmax(0,1fr)` grid column fixes document width but
leaves 209 px of content. Capping the input minimum at its available
width and wrapping tags fits the 206 px preview. Add
`dioxuspress-component-library` and switch to Touch. The same
trial still needs 209 px. Check the remove targets for overlap
when tags wrap, including long values without separators.

Type `pinyin` and dispatch a cancelable Enter keydown with
`isComposing: true`. Both engines cancel the event, create a tag
and empty the draft. In Chromium, focus the input and send
`Input.imeSetComposition` with `pin` then `pinyin` via Playwright's
CDP session. Press Enter. The browser reported a trusted keydown
with `isComposing` still true. The tag appeared before any
`compositionend` event. Exercise Backspace, pasted commas,
duplicates and form submission. The Chinese page still shows
English field and removal labels. Check bilingual instructions,
counts, clipboard output, both install modes and 0.11.0.

[M277](rfcs/0132-tags-input.md) keeps the draft during composition,
wraps long tags and reserves a separate removal target for each
Touch chip. The Topics example keeps a visible hint in both languages.
Its 0.11.0 layout overrides work independently of the composition fix,
which requires an updated component.

### M278 baseline

Check Pagination with one sibling at the last page. Extract
`PaginationRangeItem` and `pagination_range` from `pagination.rs`
and run `pagination_range(total, total, 1)` in a small Rust program.
With `total = u32::MAX - 1` the result has seven entries. With
`total = u32::MAX` the exclusive upper bound overflows in debug.
With `rustc -O` only the first page and the ellipsis remain. Test
the final page and its neighbors in the crate and CLI template.

At 320 px in both languages, double the root font size. In Chrome
159 and WebKit 26.5 the summary example needs 317 px inside a 206 px
preview and the page grows to 374 px. Allowing the page-size row to
wrap and the grid column to shrink fits the preview. Check both
examples for localized previous and next actions, selected page and
page size, disabled boundaries, keyboard focus and Touch. Verify both
install paths and 0.11.0.

[M278](rfcs/0133-pagination.md) keeps the last page at the integer
limit. Both bilingual examples retain focus on a page as gaps move.
At narrow widths, the actions use arrows and the three page sizes
line up with the columns of page numbers. The full names remain
available to assistive technology.

### M279 baseline

Open Separator at 320 px. At double text the single preview needs
332 px inside 206 px, taking the document to 389 px in both languages
in Chrome 159 and WebKit 26.5. Allow wrapping in the preview and add
`flex-wrap` to the last row. The page fits, but the second separator
and Source start 72 px below the top of a 40 px row. Compare a
layout that keeps each label intact and its divider between items.
Check the English strings on the Chinese route and in both recipes.

At normal size emulate forced colors in Chromium. Both lines and
the canvas turn white. The lines have zero border width and no
outline. A `CanvasText` outline restores visibility but makes each
divider look like two rules. Try a single line in each orientation
and check both decorative and semantic uses. Include an existing
0.11.0 copy in the comparison.

[M279](rfcs/0134-separator.md) uses system text color in forced
colors. The bilingual schedule fits 206 px at double text. Only the
horizontal rule separates sections. The verticals are decorative.

### M280 baseline

On Switch at 320 px, set the root font size to 200%. In Chrome 159
and WebKit 26.5, the English settings example needs 331 px inside
206 px, taking the page to 388 px. In Chinese the page stays at
320 px but the example still needs 240–241 px. Allow the labels to
break long words and let the settings rows wrap. Both examples fit,
but the first Touch label in English occupies five lines and splits
two words. Trial a single column with a 0.15 rem gap under each
switch. The label takes three lines with both words intact. Stacking
the settings rows with 0.375 rem padding and gap reduces that preview
from 1,934 to 1,530 px high. Check that each switch stays with its
label and the required setting retains its description.

In Chromium forced colors, Tab to Wi-Fi. The track and thumb both
compute to white with no shadow or focus outline. Try `ButtonText`
on the thumb. Its position becomes visible again. Recheck focus,
checked and disabled states, RTL travel, reduced motion and the
raised finish. Preserve the six enabled controls' Touch targets.
With normal text, nine points per control already hit in both engines.

[M280](rfcs/0135-switch.md) keeps the thumb distinct across the
presets and in forced colors. At double text the track inset is
4 px on either end. Both examples switch to a single column and
keep the controls inside the 206 px preview.

### M281 baseline

Open Aura at 320 px in either language and set the root font size
to 200%. Chrome 159 and WebKit 26.5 both measure 387 px of document
width. The two previews take 222 and 330 px inside 206 px. Both
still show English content on the Chinese route.

Try `overflow-wrap: anywhere` and one shrinkable grid column. The
page fits but the Spotlight descriptions have just 12 px of text
width and each takes 25 lines. Reducing wrapper padding to 0.375 rem
and card body padding to 0.5 rem leaves 148 px for each paragraph.
The two previews still need 258 and 226 px with the original glow
layers. Limiting the negative insets to the wrapper padding brings
both down to 206 px. Compare the glow on light and dark cards and
retain the different spreads on wider layouts. Check that decorative
layers ignore taps and stay out of the accessibility tree.

[M281](rfcs/0136-aura.md) keeps the glow behind adjacent cards and
uses blur for the spread. At double text both previews fit within
206 px in both languages. The sunrise and sunset times stay on a
single line. The pier examples name the open and closed states.

### M282 baseline

At 320 px with double text, Avatar and Mask both need 377 px in
Chrome 159 and WebKit 26.5. Test both languages and directions.
On Avatar, wrapping the rows reduces the group preview from
304 to 208 px. Four overlapping 64 px avatars still need 208 px.
Try a smaller size or fewer visible members. With 60 px avatars
the stack takes 192 px. Check the count and status announcements.

On the first Avatar at normal text size, replace the image source
with `data:image/png;base64,AA==` and wait for an error. In both
browsers the initials start 40 px into a clipped 40 px frame.
Hiding the failed image gives the initials the whole frame. Test
failure, recovery with a new source and the accessible name.

On Mask, wrapping the gallery rows reduces its preview from 320 to
206 px. Inspect all three half stars. The example colors the outer
shape and clips a transparent child. Removing the inner clip leaves
each screenshot unchanged in both browsers. Move the fill to the
child and repeat. All three images now change. Test which half is
visible in RTL and compare the cost of emitting `data-mask-shape`
with the [Aura measurements](rfcs/0136-aura.md#delivery-experiment).

[M282](rfcs/0137-avatar-and-mask.md) fits both pages in 320 px.
Four 56 px avatars now overlap by 8 px each, taking 200 px in
total. A new photo can replace a failed one. The three stars
show their partial fills in both directions.

### M283 baseline

At 320 px with double text, Navigation Menu needs 375 px in
Chrome 159 and WebKit 26.5. Press Enter on Solutions. Document
width grows to 663 px. Wrapping the lists and navigation reduces
that to 449 px. Allowing the tracks and links to shrink, wrap text
and grow vertically gives 320 px. Check the open panel, keyboard
order, nested menu and destinations. Blog points at an absent
`#blog` and the solution links all point at `#`.

On Progress, the three previews need 299, 206 and 277 px in a
206 px track. Wrapping their flex rows brings the page from 356 to
320 px. Check three of five files. The current demo announces
`60.000004` as its numeric value and shifts the fill left by 40%
in both directions. Both browsers keep a 150 ms transition under
reduced motion. In Chromium forced colors, all ten fills match
their track color. Also render the component with a negative or
NaN maximum. The current `aria-valuenow` expression calls
`value.clamp(0.0, max)`, which panics for either input.

[M283](rfcs/0138-navigation-menu-and-progress.md) brings both pages
back to 320 px, including the open nested menu. The 15 links lead to
the catalog, guides, components and blocks in the selected language.
Upload now reports files out of five and keeps the count when the
reader switches languages.

### M284 baseline

At 320 px with double text, Item takes 355 px in Chrome 159 and
WebKit 26.5. The selected row leaves zero width for Grace Hopper
and her email address. Wrapping the row fits the page but gives the
content only 62 px. A 9 rem flex basis and wrapping the name and
address give it 158 px on its own line. At normal size, the address
already needs 135 px in 108 px. Check the actual text as well as the
page width. Preserve explicit truncation when requested.

On Kbd, the size row takes 286 px in Chrome and 291 px in WebKit.
Wrapping the row fits the 206 px preview in both browsers. Try long
key names and localized shortcut instructions. Check the displayed
command against the site's shortcut before changing the key primitive.

[M284](rfcs/0139-item-and-kbd.md) keeps both pages within 320 px.
The contact list gives names and addresses 150 px at normal text
and 174 px at double text. Stars toggle independently. The keyboard
reference pairs each action with its keys, including Shift + Tab.

### M285 baseline

At 320 px with double text both browsers give Swap a 276 px row
inside a 206 px preview. The icon buttons shrink to 42 px wide
and the sound label takes 80 px inside 78 px. Wrapping the row
keeps the two icons square and moves sound to its own line. In Touch,
probe the center and offsets of ±21 px on both axes. Both 44 px icons
miss three corners in Chrome and WebKit. A temporary 48 px minimum
passes all nine points. In Chrome forced colors, Tab to Like and check
the outline. The button has focus with no outline or shadow. Give
the sound toggle a stable accessible name across its two states.

Text Rotate needs 241 px in a 142 px heading. Limiting its width
alone brings the page back to 320 px while the words stay clipped.
Allowing long words to break fits every layer in Chrome and WebKit.
Keep the timer behavior. With reduced motion the index stayed at zero
for 2,850 ms. With motion enabled it advanced to one and stayed there
after Pause. Check each word and both languages.

[M285](rfcs/0140-swap-and-text-rotate.md) keeps both pages inside
320 px. Swap covers the corners of its Touch area and has a visible
focus outline in forced colors. Text Rotate lets readers pin each
platform or resume automatic rotation. The controls stay usable when
the system disables motion.

### M286 baseline

At 320 px and double text, applying `overflow-wrap: anywhere` to
every preview hides three different issues. The documents fit but
the second Accordion example squeezes Collapse all into 56 px of
height for 76 px of content in Chrome. The Data Table Next button
needs 91 px in 62 px. Let each action group wrap instead. Accordion
also needs its headings and region content to break long words.
With those changes the controls and previews fit in both browsers.
Test all three Accordion examples in both languages and check
keyboard focus after switching panels.

The Checkbox add-on cards need 264 px in English and 257 px in
Chinese inside a 206 px preview. The Chinese page still passes the
document width check. Breaking words leaves 84 px for descriptions.
Reducing card padding and column gap to 0.375 rem in the narrow
preview gives them 136 px. Verify the checkbox targets, prices
and text spacing before choosing a layout.

### Recheck at double text size

Repeat the [M260 measurement](rfcs/0115-breadcrumb.md#heading-results)
on optimized Pages. After [M286](rfcs/0141-accordion-and-example-reflow.md)
all 102 component documents fit at 320 px and 200% root text in both
languages in Chrome 159 and WebKit 26.5. Accordion previously needed
327 px in both languages. Data Table and Checkbox needed 338 px and
321 px respectively in English.

Keep the separate preview check. In both browsers eight English
previews and nine Chinese previews still exceed their boxes by more
than 1 px. Start with Countdown and Collapsible where text extends
into the padding. Check visible text and focus bounds before changing
intentional local scrolling, such as the code window in Mockup.
The [survey notes](rfcs/0141-accordion-and-example-reflow.md#preview-follow-up)
list the remaining examples.

### Next candidate for M287

Measure source copies separately from compiled size. In a clean
`dxui init --copy` project, `dxui add data-table` writes 16 Rust files
under `src/components/ui` (189,771 bytes including `mod.rs`).
The template uses only `utils`. Keeping `data_table`, `utils`,
`class_merge`, `class_merge_table` and the matching module declarations
leaves five files (126,520 bytes). A Dioxus 0.7.10 library with those
files passes `cargo check --offline` on the host and with
`--target wasm32-unknown-unknown`. The crate feature is already independent.

Try removing Table, Pagination, Checkbox and Command from the default
copy list. Show how to request them explicitly and keep files that
readers have already copied. Check the Users and Releases examples,
Dashboard and Files blocks, and the scoped CSS scan. Preserve the
published CLI path. With `dxui` 0.11.0 the Releases app fails its Wasm
check if the site omits `serde`, `serde_json` and `wasm-bindgen`.
The same app compiles with only Dioxus after narrowing its module
list to Data Table, Button and their required helpers. Both lists
compile with the current site manifest.

### M287 results

[RFC 0142](rfcs/0142-data-table-source-copies.md) records the change
from 16 to five files. Both Data Table examples generate smaller
stylesheets, with a four-byte difference in the Releases example's
compressed Web code when keeping the same manifest. The site still
supports CLI 0.11.0. Named source checks now build independent Web
consumers, including code guarded by `web!`.

### Next candidate for M288

Check Countdown and Collapsible at 320 px in English and Chinese.
Use 100% root text as the control. In Chrome 159 and WebKit 26.5,
the 262 px previews fit. At 200%, both have 206 px. In Countdown,
the seconds value reaches 39 px past the preview edge. In Collapsible
the closed trigger extends 15 px past it. Press Enter and compare
text ranges with the preview bounds. The last repository name
extends 12 px past the edge in Chrome and 17 px in WebKit.

Try two columns for narrow timer cards and allow the disclosure
header to wrap. Keep timer digits stable and preserve keyboard
focus. Localize both examples and check the timer after navigation
and the open panel across language changes. Recheck the [remaining
preview list](rfcs/0141-accordion-and-example-reflow.md#preview-follow-up)
separately from page width.

### M288 results

[RFC 0143](rfcs/0143-countdown-and-collapsible.md) records the
timer direction, disclosure state and bilingual layouts. Both
examples fit the 206 px preview. The survey now flags six English
previews and seven Chinese previews at 200% root text. Neither
browser observed page overflow in the initial state of the 102
component pages. Opening a panel can change that result.

### Next candidate for M289

Open `/components/megamenu` at 320 × 760 in English and Chinese.
Press Enter on the trigger. In Chrome 159 and WebKit 26.5, at
100% root text the page stays at 320 px and the 262 px preview
fits the open panel. At 200%, the closed trigger extends 36 px
past the preview. Opening it grows the page to 426 px. The panel
has 254 px inside the border and its column alone needs 288 px.
The last link reaches 106 px past the viewport.

Compare Escape on the trigger with Escape on the first link.
Both close the panel. Only the first leaves the trigger focused.
Check the navigation disclosure's semantics, keyboard focus, RTL
placement and available space with all eight links, including
long translations. Keep the example usable with the published
CLI and crate. Recheck the closed and open states separately
before moving on to the other [preview findings](rfcs/0143-countdown-and-collapsible.md#preview-survey).

### M289 results

[RFC 0144](rfcs/0144-megamenu-navigation.md) records the disclosure
semantics, Escape behavior and bilingual example. Opening Megamenu
keeps the page at 320 px with both text sizes. All eight links fit
and the installation instructions follow the open panel in Tab order.

### Next candidate for M290

Check the vertical example at `/components/carousel` in Chrome 159
and WebKit 26.5 with reduced motion and a 320 × 760 viewport. Select
each dot with Enter. At 100% root text all three tips fit in both
languages. At 200%, the controls need 231 px in a 206 px preview.
Compare each selected paragraph's text ranges with the clipping
viewport. The first two English tips end 45 px below it. The last
starts 154 px above it. The Chinese tips still fit vertically.

Keep the slide stride uniform as text wraps, and test both the
horizontal and vertical examples at Default and Touch. Verify keyboard
looping after a language change. Dispatch ArrowDown with `isComposing`
on the vertical Next button. Both browsers advance to slide two.
Check that handling composition preserves ordinary arrow keys and
the existing reduced motion behavior. Repeat the [preview survey](rfcs/0144-megamenu-navigation.md#preview-survey).

### M290 results

[RFC 0145](rfcs/0145-carousel-reflow.md) records the shared slide
height, nested direction changes, IME handling and keyboard focus.
All three tips fit at 200% root text. The horizontal controls move
below the illustration when it is too narrow for overlay buttons.

### Next candidate for M291

Open `/components/empty` at 320 × 760 in Chrome 159 and WebKit 26.5.
At 100% text, toggle each of the three examples twice. All labels
fit. Repeat with 200% root text and compare the text range to the
button box, including the states reached after the first click.
The Chinese search preview initially exceeds its 206 px width by
11 px in Chrome and 9 px in WebKit. Clearing the filters removes
that overflow but the label for restoring the query extends about
84 px above and below a 64 px button.

Inspect both states of Projects and Permission as well. Their
Chinese buttons also lose text space without widening the page.
In both browsers, reducing inline padding to `min(1rem, 4%)`
alone let the Chinese project button fit. It left the English
restore label 24 to 25 px outside the button and the Chinese
search query still overflowed. In a browser experiment, treating
the button height as a minimum and allowing the query to wrap
resolved both issues. The English restore button grew to 120 px.
Test a standalone small Button at the same width before changing
shared sizing. Check the filter badges, keyboard activation and
Touch in both install modes before repeating the
[survey](rfcs/0145-carousel-reflow.md#preview-survey).

### M291 results

[RFC 0146](rfcs/0146-empty-reflow.md) covers the narrow Empty
layout, reversible actions and per-example installation costs.
The [survey](rfcs/0146-empty-reflow.md#preview-survey) now checks
button labels separately from preview width.

### Next candidate for M292

Start with Navbar and Footer. Open `/components/navbar` at
320 × 760 with 100% root text in Chrome 159 and WebKit 26.5.
The first preview reports a matching client and scroll width
of 262 px. Compare each link and button rectangle to the preview
before focusing anything. The Docs link ends 50 px beyond it,
and Sign in ends 121 px beyond it. The wrapper clips the row.
At 200%, Sign in ends 527 px beyond the preview. Repeat on the
surface example and the search field. Check both input text and
focus after switching languages.

Open `/components/footer` with the same settings. At 200% the
columns, centered links and newsletter extend past their frames.
In both components check all six examples at 320 and 1366 px,
including keyboard access, working actions and the copied apps.
Visit the local destinations in the optimized Pages build.
`/components`, `/themes`, `/docs` and `/icons` returned 404 in
both browsers. The getting started and theming guides, blocks
and actual component routes returned 200.

In each language, seven of the 25 same-origin links in the
102 pages' initial previews point to those four missing paths.
Scan `[data-site-example-preview] a[href]` in the built site.
Also check `[data-site-reference] a[href]`. The English Date
Picker reference links to `/components/calendar#keyboard-behavior`.
The target page exists but the site assigns `id="keyboard"`.
Check the fragment after mounting and the Markdown destination
separately.

Follow with the [remaining preview and action checks](rfcs/0146-empty-reflow.md#preview-survey).
Include the Message and Bubble layout with bilingual content
and long words. The current sample still says 67 routes.
Use a stable conversation independent of the catalog size.

### M292 results

[RFC 0147](rfcs/0147-navigation-reflow.md) covers the shared
Navbar and Footer defaults and the six bilingual examples. The
site now checks the paths and fragments in initial previews and
reference links against the rendered pages in each language.

### Next candidate for M293

Open `/components/message` and `/components/bubble` at 320 px
with 200% root text. Start with the
[avatar alignment experiment](rfcs/0147-navigation-reflow.md#preview-survey).
Make room for message text in narrow containers while keeping the
sender's avatar at the correct edge. Include messages without an
avatar, both directions, long unbroken text, metadata, reactions
above and below the bubble, and the current wide layout.

Localize the thread and both Bubble examples. Replace the old
route count with a conversation that can stay current. Keep
`message` independent of `bubble` for apps with their own message
surface. Check both installation modes and the preview survey.
Then revisit Mockup, Radial Progress, Typography and the remaining
multi-line buttons.

### M293 results

[RFC 0148](rfcs/0148-message-reflow.md) covers avatar alignment,
line wrapping in standalone bubbles and the bilingual poster
review examples. The thread uses two features. Apps can still
use `message` alone for a custom surface or `bubble` for reactions.
The [Chat block](blocks/chat.md) keeps the draft and pending
files during IME input. Its source-copy test also checks the
first and last messages with a long filename in the composer.

### Next candidate for M294

Repeat the [preview survey](rfcs/0148-message-reflow.md#preview-survey).
Start with the Mockup phone notch and the clipped text inside
the browser and window. Keep long terminal lines reachable.
Check the large Radial Progress ring and its two controls
separately. Test Typography inline code in WebKit as well as
Chrome. Keep ordinary inline code on the same line as its
surrounding text when space allows. Retest the four examples
in both languages and installation modes.

Track the remaining multi-line actions separately. Measure
text bounds inside the buttons in Dialog, Drawer, File Input,
Sonner and Textarea before changing shared Button sizing.

### M294 results

[RFC 0149](rfcs/0149-preview-reflow.md) covers the Mockup frames,
Radial Progress and Typography. All four examples have English and
Chinese versions. The narrow navigation test now checks the preview
width on every component page. Wider text in Alert Dialog, Button
and File Input also exposed layout issues in the examples. The
shared Button sizes are unchanged.

### Next candidate for M295

Compare the [button text rectangles](rfcs/0149-preview-reflow.md#button-text-rectangles)
with the edges of the triggers in Dialog and Drawer and actions
in Sonner and Textarea. Use the File Input action as a passing
control. Test all three densities, icon sizes, explicit height
overrides and the raised finish before changing shared sizing.
Check the open panels and keyboard interaction as well as the
initial previews. Keep the app's minimum touch target.

### M295 results

[RFC 0150](rfcs/0150-button-label-reflow.md) covers five long
actions in Dialog, Drawer, Sonner and Textarea. Both browsers
went from 35 overhangs to zero across 1,296 button instances.
Applications keep their existing Button sizes and overrides.
The two overlay examples scroll on short screens. Sonner stacks
can scroll and the message and actions can wrap independently.
Both notification examples have English and Chinese versions.

### Next candidate for M296

Repeat the [visible label survey](rfcs/0150-button-label-reflow.md#additional-label-survey)
on both Sidebar examples. At 320 px with 200% text, the right
panel starts beyond the edge of its clipped preview. Check the
trigger, collapsed rail, active item and focus return at both
edges. Verify off-canvas navigation, keyboard shortcuts, language
changes and copies built with 0.11.0. Keep the icon-only alignment
controls in Button Group as a passing control.

See [RFC 0151](rfcs/0151-sidebar-preview-reflow.md) for the measured
layout and focus failures and [M296](../TODOs.md#m296-sidebar-preview-reflow)
for the implementation order.

### M296 results

Sidebar restores focus after pointer activation and backdrop
clicks inside focusable containers. Escape closes the top layer.
Both examples fit the narrow preview and keep the selection
on language changes. See [RFC 0151](rfcs/0151-sidebar-preview-reflow.md)
for keyboard results, 0.11.0 differences and scoped CSS measurements.

### Next candidate for M297

Repeat the [inner clipping survey](rfcs/0151-sidebar-preview-reflow.md#inner-clipping-survey)
on the three Hero examples and the phone Dock. At 320 px and
double text, 59 of the Profile button's 68 px sit beyond the
preview. Check text and control bounds, touch targets and keyboard
access to the last item. Exercise the sign-in fields, localized
actions and both installation paths. Keep Carousel's hidden
slides as a passing control.

See [RFC 0152](rfcs/0152-hero-dock-preview-reflow.md) for the
layout experiments and [M297](../TODOs.md#m297-hero-and-dock-preview-reflow)
for the two example changes.

### M297 results

The phone Dock keeps its four labels and the selected page.
Hero links to the guides and catalog. The sign-in card checks
the form locally and keeps focus clear of the sticky header.
See [RFC 0152](rfcs/0152-hero-dock-preview-reflow.md) for the
browser checks and installation sizes.

### Next candidate for M298

At 320 px and double text, open `/components/attachment?lang=en`.
Focus the first Remove action and press Enter. Both Chrome and
WebKit leave focus on `body`. The row needs 271 px inside 206 px,
and the gallery gives `CHANGELOG.md` 52 px for 186 px of text.
Check removal of the first, middle and last files and restoring
the list. Verify filenames, localized actions, keyboard focus,
touch access and both installation paths. Distinguish intentional
scrolling from lost content using the
[M297 survey](rfcs/0152-hero-dock-preview-reflow.md#follow-up-survey).

[RFC 0153](rfcs/0153-attachment-preview-reflow.md) records the
layout experiment and [M298](../TODOs.md#m298-attachment-preview-reflow-and-focus)
tracks both examples.

### M298 results

Both Attachment recipes show full names, file sizes and localized
states. Removing and restoring files keeps keyboard focus in the
list or on Restore. Default descriptions and actions now use the
foreground token. Touch actions include their rounded corners.
See [RFC 0153](rfcs/0153-attachment-preview-reflow.md#shared-defaults-results)
for the preset checks, CSS sizes and 0.11.0 compatibility.

### Next candidate for M299

Open `/blocks/chat?lang=en` at 320 by 560 px. Drop `a.md`, `b.md`
and `c.md` together on the composer. Press Enter on Remove for
`b.md`, `c.md` and `a.md` in turn. Chrome 159 and WebKit 26.5
leave focus on `body` after all three removals. The Chat block
owns a separate queue keyed by position and filename. Check focus
on the next file, previous file and empty composer, duplicate
names, pending text, IME composition and sending. Keep this in
the block so apps can choose their own empty-list action.

[M299](../TODOs.md#m299-chat-attachment-focus) follows
[RFC 0154](rfcs/0154-chat-attachment-focus.md) for queue identity,
focus after removal and reachable actions in the scrolling area.

### M299 results

Chat keeps the draft and moves focus to a remaining file or the
editor. Pending files wrap into rows with 44 px Remove targets.
The button names include size and position for multiple files.
See [RFC 0154](rfcs/0154-chat-attachment-focus.md#reaching-the-focused-file)
for the keyboard and touch checks and source copy migration.

### Next candidate for M300

The Marker and Indicator examples from the
[M297 survey](rfcs/0152-hero-dock-preview-reflow.md#follow-up-survey)
also need a narrow text check. At 320 px and double text, the
first Marker gives 110 px to a 334 px sentence. The New badge on
Indicator extends 9 px beyond the preview.

[M300](../TODOs.md#m300-marker-and-indicator-reflow) follows
[RFC 0155](rfcs/0155-marker-indicator-reflow.md) for bilingual
examples, readable messages and an interactive unread count.

### M300 results

The Marker example wraps both messages. Indicator leaves room
for each badge, passes clicks through the decorative count and
keeps its read state across language changes. See
[RFC 0155](rfcs/0155-marker-indicator-reflow.md#indicator-results)
for the narrow column check. Both examples keep their feature
lists and use the public 0.11.0 API.

### Next candidate for M301

Open the Badge composition example at 320 by 560 px with Touch
selected. In Chrome 159 and WebKit 26.5 the Inbox button passes
`hitGrid` but Remove Dioxus 0.7 is 16 px square and misses eight
of nine points. Press Enter on it. Focus falls back to the page
body. Check the next and previous tags and Reset tags after
removal. The status labels also stay in English on the Chinese
page. Start with the example's own buttons and state.

[M301](../TODOs.md#m301-badge-labels-and-removable-tags) follows
[RFC 0156](rfcs/0156-badge-tags.md) for bilingual labels, usable
tag buttons and focus after removal and reset.

### M301 results

The three Badge examples follow the site's language selection.
Removing a tag keeps focus on the next available action. Users
can restore tags after any removal and toggle the unread count.
Only the interactive example needs Button. See
[RFC 0156](rfcs/0156-badge-tags.md#composition) for the keyboard
and Touch checks and the scoped CSS measurements.

### Next candidate for M302

At 320 by 560 px in Chrome 159 and WebKit 26.5, open
`/components/file-input?lang=en`. Select `a.txt` and then a file
named with 72 consecutive x characters and `.txt`. The first
preview fits the short name but scrolls to 559 px in a 262 px
column for the long one. In the dropzone, the picker accepts
two files named `sample.txt` despite the advertised PDF, PNG
and JSON limit. Check the picker and drop paths together,
including duplicate names, file sizes and localized feedback.

[M302](../TODOs.md#m302-file-selection-and-drop-feedback) follows
[RFC 0157](rfcs/0157-file-input-examples.md). Keep the basic
picker small and check the dropzone limits on both input paths.

### M302 results

Documents mirrors the native selection and wraps long names.
The dropzone applies the displayed limits to both input paths and
explains each skipped file. Both examples keep their state when
switching languages. See the [boundary cases and CSS sizes](rfcs/0157-file-input-examples.md#dropzone).

### Next candidate for M303

Open `/components/alert?lang=en` at 320 by 560 px and double
text. Select Touch for the actions example. In Chrome 159 and
WebKit 26.5 the three actions each pass nine hit points. Put
the preview inside a form and count prevented submits. Enter
on Retry submits once. Dismiss and Show update notice each
leave focus on the page body. All three previews still use
English after a switch to Chinese. Check the titles in both
engines and preserve the retry count while changing languages.

[M303](../TODOs.md#m303-alert-examples-and-keyboard-focus) follows
[RFC 0158](rfcs/0158-alert-examples.md). Check wrapped titles and
both install modes before testing keyboard actions inside a form.

### M303 results

All three Alert examples now follow the selected language.
Retry, Dismiss and Show update notice work inside forms and
keep a visible focus target. See the [keyboard and touch checks](rfcs/0158-alert-examples.md#keyboard-and-touch).
Of 182 live examples, 163 now have bilingual entry points.

### Next candidate for M304

Open `/components/toast?lang=en` at 320 by 560 px and select Touch.
In both examples, Chrome 159 and WebKit 26.5 miss three of nine
points on the 44 px close button at normal text. At double text
the 88 px button passes. Undo passes at both sizes. In a form,
Enter on Archive message or Success submits once. Closing the
notification leaves focus on the body. Both previews remain in
English after switching to Chinese. Check the shared close button,
the trigger types and focus after dismissal, including timeout.

[M304](../TODOs.md#m304-toast-targets-and-dismissal-focus) follows
[RFC 0159](rfcs/0159-toast-targets-and-focus.md). Verify the shared
defaults with the existing examples first, then check the updated
recipes with both local builds and the published 0.11.0 components.

### M304 results

Toast leaves the page clickable between messages. The two examples
now preserve focus on manual dismissal and leave outside focus alone
on timeout. Both recipes use Toast and Button. See the [example
checks](rfcs/0159-toast-targets-and-focus.md#examples). Of 182 live
examples, 165 now have bilingual entry points.

### Next candidate for M305

Open `/components/slider?lang=en` at 320 by 560 px and select Touch.
In Chrome 159 and WebKit 26.5 the basic controls pass nine hit points
at normal and double text. The range preview fits at normal text.
At 200%, `previewTextOverflow` reports overflow in RTL at `$20–$80`
and in LTR after End on the upper and then the lower thumb (`$190–$200`).
Three of nine points initially miss the lower thumb at double
text. Check actual dragged values as well as hit tests because the
track selects the nearest thumb. The labels and accessible names
stay in English after a language switch.

[M305](../TODOs.md#m305-slider-focus-and-endpoint-spacing) follows
[RFC 0160](rfcs/0160-slider-focus-and-spacing.md). The price text
fits. Reserve space for the thumb at each end and check keyboard
focus when the thumbs overlap.

### M305 results

Both Slider demos fit at the ends of the track and retain their values
when the language changes. The shared styles dim disabled sliders and
keep the focused thumb on top. See the [layout and interaction
checks](rfcs/0160-slider-focus-and-spacing.md#examples). Of 182 live
examples, 167 now have bilingual entry points.

### Next candidate for M306

Check the Status, Spinner and Loading examples at 320 by 560 px.
In Chrome 159 and WebKit 26.5, `status_sizes` still pulses when the
preview has `data-dxui-motion="off"` or the browser requests reduced
motion. Spinner and Loading stop in both cases. The standalone
medium status dots grow from 8 to 16 px at double text. Check
the size captions against the rendered dots. All four examples
keep English text or accessible names after a switch to Chinese.
Verify both install modes and keep the motion preferences intact.

[M306](../TODOs.md#m306-status-and-loading-examples) follows
[RFC 0161](rfcs/0161-status-and-loading-examples.md). Check the
published 0.11.0 installs separately since their loading indicators
predate the shared motion rules.

### M306 results

The four examples now have captions in both languages. In the site
and copied code, motion can stop without losing the visible text or
accessible names. See the [CSS comparison](rfcs/0161-status-and-loading-examples.md#styles).
Of 182 live examples, 171 now have bilingual entry points.

### Next candidate for M307

Open the Fab speed dial at 320 by 560 px on the English page.
At double text, the Photo label starts 46 px outside the clipped
206 px frame in Chrome 159 and WebKit 26.5. Escape returns focus
to Create. Choosing Photo with Enter or Space leaves focus on the
document body at both normal and double text. Check focus after
an action that deliberately moves it elsewhere as well. Verify
translated results, keyboard and touch input and both install modes.

[M307](../TODOs.md#m307-fab-speed-dial) follows
[RFC 0162](rfcs/0162-fab-speed-dial.md). Verify the shared focus
behavior before changing the example and checking 0.11.0 installs.

### M307 results

The Fab group restores focus after closing and respects a caller's
focus transfer. The live example and its copies preserve the result
across language changes. See the [Fab measurements](rfcs/0162-fab-speed-dial.md#example).
Of 182 live examples, 172 now have bilingual entry points.

### Next candidate for M308

At 320 by 560 px, focus Rust in the Filter example. Right Arrow
leaves Rust checked. Tab followed by Space selects WASM. Pressing
Enter on Clear filter removes the button and leaves focus on the
document body in Chrome 159 and WebKit 26.5. At double text the
group needs 151 px in 142 px. Switching to Chinese keeps the English
group name, reset label and result. Check keyboard movement, focus
after reset, controlled selections and compact layouts in both
installation modes.

[M308](../TODOs.md#m308-filter-keyboard-and-reset) follows
[RFC 0163](rfcs/0163-filter-keyboard-and-reset.md). Verify the shared
keyboard behavior first, then check both languages and delivery paths.

### M308 results

Filter now shares RadioGroup navigation and returns focus to an
option after a keyboard reset. The [example](rfcs/0163-filter-keyboard-and-reset.md#example-verification)
keeps the topic when switching languages. Of 182 live examples, 173
now have bilingual entry points.

### Next candidate for M309

At 320 by 560 px on the Resizable page, double the text size and
press Home on the separator. Chrome 159 and WebKit 26.5 both clip
Files inside the 20% panel. End clips Editor. Switching to Chinese
keeps the English panel labels and separator name. Check the labels
at both limits, the drag target and visible keyboard focus in both
installation modes. Keep the existing RTL key decision separate.

[M309](../TODOs.md#m309-resizable-handles-and-panel-labels) follows
[RFC 0164](rfcs/0164-resizable-handles-and-labels.md). Start with
the vertical group's offset touch strip and keyboard focus, then
check the bilingual example at both limits.

### M309 results

Resizable keeps the Touch strip centered and shows keyboard focus in
forced colors. The [example](rfcs/0164-resizable-handles-and-labels.md#panel-labels)
fits both labels at each limit and keeps the split across language
changes. Of 182 live examples, 174 now have bilingual entry points.

### Next candidate for M310

Open Diff at 320 by 560 px with 200% text. In Chrome 159 and
WebKit 26.5, the lower edges of both captions are 117 px below the
116 px frame. Home and End each leave 33 px of the 64 px grip visible.
Chrome loses the keyboard ring in forced colors. Switching languages
keeps the captions, slider name and position readout in English. Check the divider
at both limits, preserve the intended crop of the comparison layers
and keep both installation modes usable.

[M310](../TODOs.md#m310-diff-divider-and-captions) follows
[RFC 0165](rfcs/0165-diff-divider-and-captions.md). First fix the
grip and focus in both delivery modes, then move bilingual captions
out of the comparison layers.

### M310 results

Diff keeps the grip in view at both endpoints and the split at its
actual position. The [lighthouse example](rfcs/0165-diff-divider-and-captions.md)
keeps both labels outside the crop. Of 182 live examples, 175 now
have bilingual entry points.

### Next candidate for M311

Open Code Tabs at 320 by 560 px with 200% text. In Chrome 159 and
WebKit 26.5 the selected Typst tab starts 316 px into a 206 px list
at scroll offset zero. Home and End scroll to the focused tab, but
in Chrome forced colors neither the tab nor its panel shows focus.
Switching to Chinese keeps the list name and sample text in English.
Check the initial selection, focus and bilingual example while
retaining horizontal scrolling for long code lines.

[M311](../TODOs.md#m311-code-tabs-visibility) follows
[RFC 0166](rfcs/0166-code-tabs-visibility.md). Check the shared
component and CLI template first, then the bilingual comparison.

### M311 results

Code Tabs wraps its labels while the code scrolls independently.
The [example](rfcs/0166-code-tabs-visibility.md) compares the same
release checklist in Markdown, LaTeX and Typst. Of 182 live examples,
176 now have bilingual entry points.

### Next candidate for M312

At 320 by 560 px in Touch with double text, open Message Scroller
and receive a message. Press Enter on Jump to latest. Chrome 159
and WebKit 26.5 clear the unread state and move focus to the page
body. The viewport stays at offset zero with Message 9 ending
714 px below its bottom edge. Switching to Chinese leaves the
messages and buttons in English. Check real scroll and focus in
the demo, including when reading older messages. Keep the library's
controlled scroll intent separate from the app's scroll policy.

[M312](../TODOs.md#m312-message-scroller-jump) follows
[RFC 0167](rfcs/0167-message-scroller-jump.md). Start with the
shared controls, then wire the example to the actual viewport.

### M312 results

The [Message Scroller example](rfcs/0167-message-scroller-jump.md)
holds the reader's place, counts unread messages and follows the
latest message once the viewport reaches the bottom. The button
returns focus to the transcript. Of 182 live examples, 177 now
have bilingual entry points.

### Next candidate for M313

Open `/components/link?lang=en` and select Corporate. The secondary
link labeled Hover underline has 1.00 to 1 contrast on the page.
In Pastel the Primary link has 1.37 to 1. With transitions disabled
to measure settled colors, Chrome 159 and WebKit 26.5 both found
at least one low contrast label in 29 of 33 presets. Setting only
the link text to the foreground token cleared those failures.
Check how to retain variant cues, underlines and hover states.
In Chrome forced colors the focused link has no visible outline
or shadow. Switching to Chinese leaves all five labels in English.

[M313](../TODOs.md#m313-link-contrast-and-destinations) follows
[RFC 0168](rfcs/0168-link-contrast.md) for theme contrast,
keyboard focus and bilingual link destinations.

### M313 results

[Link](rfcs/0168-link-contrast.md) keeps text readable on all
33 presets. The example shows nine variants, labels the new
tab and keeps the language in each component guide URL.
Of 182 live examples, 178 now have bilingual entry points.

### Next candidate for M314

Open `/components/hover-gallery?lang=zh` at 320 by 560 px with
reduced motion enabled. Tab to the middle zone, move the pointer
over it and move outside. Chrome 159 and WebKit 26.5 leave focus
on the second button but mark the first as pressed. Neither
engine shows a keyboard outline. The image still fades for
200 ms, and all three images appear in the accessibility tree.
Check how to separate pointer preview from keyboard selection,
respect motion settings and localize the image names, controls
and instructions in copied examples.

[M314](../TODOs.md#m314-hover-gallery-selection) follows
[RFC 0169](rfcs/0169-hover-gallery-selection.md) for pointer
preview, keyboard selection and a bilingual product example.

### M314 results

[Hover Gallery](rfcs/0169-hover-gallery-selection.md) returns
to the selected view after a pointer preview. Only the current
image appears in the accessibility tree. The copyable camera
example brings bilingual entry points to 179 of 182 examples.

### Next candidate for M315

Open `/components/stack?lang=zh` at 320 by 560 px. Set the
preview's `dir` to `rtl` and enable reduced motion. In Chrome
159 and WebKit 26.5, `StackAlign::End` still translates the third
layer 16 px to the right, or 32 px with double text. Reversing
the translation makes it peek out on the left as expected.
The transform transition still lasts 200 ms. Check both inline
directions, motion preferences and the English-only card labels.

[M315](../TODOs.md#m315-stack-alignment) follows
[RFC 0170](rfcs/0170-stack-alignment.md) for consistent offsets,
motion preferences and a bilingual example using only `stack`.

### M315 results

[Stack](rfcs/0170-stack-alignment.md) keeps the exposed edge
visible on large cards and follows explicit HTML direction.
The guides and the interactive postcard example need only
`stack`. Bilingual entry points now cover 180 of 182 examples.

### Next candidate for M316

Open `/components/direction?lang=en` at 320 by 560 px with double
text and switch to Chinese. In Chrome 159 and WebKit 26.5 the
toggle still reads “Right to left”. The English explanation
about arrow keys takes 320 px of height in a 206 px preview,
but there is no group to navigate. Check whether a bilingual
example can demonstrate the key behavior with the smallest
install that supports it. The other example without a language
prop, Aspect Ratio, currently shows only `16:9` and `1:1`.

[M316](../TODOs.md#m316-direction-example) follows
[RFC 0171](rfcs/0171-direction-example.md) for a standalone guide
and a bilingual keyboard example using Direction and Tabs.

### M316 results

Both [Direction guides](components/direction.md) need only
`direction`. The bilingual itinerary adds `tabs` to let readers
test horizontal navigation. Tabs retains a visible focus outline
and a separate selection underline in forced colors. Bilingual
entry points now cover 181 of 182 examples.

### Next candidate for M317

Open `/components/aspect-ratio` at 320 px with double text.
Chrome 159 and WebKit 26.5 correctly size the slots to 206 by
115.875 px and 206 by 206 px. Their only content is the ratio.
Neither guide shows how to fit media. Try the same image in both
slots with a caption outside each crop. Check the subject stays
visible, captions reflow and the copied example needs only
`aspect-ratio`. Confirm invalid inputs fall back to 16:9 before
considering a change to the component.

[M317](../TODOs.md#m317-aspect-ratio-example) follows
[RFC 0172](rfcs/0172-aspect-ratio-example.md) for the image guides
and a responsive comparison of two crops.

### M317 results

Both [Aspect Ratio guides](components/aspect-ratio.md) show how
to size the image and keep its caption outside the frame. One
landscape illustrates both crops with only `aspect-ratio`.
All 182 example entry points now support English and Chinese.

### Next candidate for M318

In Chromium 149 emulate forced colors on `/components/radio-group`.
The Pro option is checked but its dot and button both render white.
Focus Free with the keyboard. It has neither an outline nor a shadow.
On `/components/toggle` and `/components/toggle-group`, focus and
pressed state also lose their visual cues. Tabs retains a system
outline and a separate selection mark. Check whether the same
approach works for radios, text toggles and icon-only toggles.

[M318](../TODOs.md#m318-choice-controls-in-forced-colors) follows
[RFC 0173](rfcs/0173-forced-colors-choice-controls.md) to distinguish
keyboard focus from the current choice.

### M318 results

In forced colors, the focused control gets an outline, the checked
radio gets a dot and each pressed toggle gets a line under its
text or icon. Touch keeps its original target. The crate and CLI
templates share the fix.

### Next candidate for M319

Measure the cost of `dioxus-shadcn-primitives` for features that
do not import it. The [three-feature experiment](rfcs/0173-forced-colors-choice-controls.md#dependency-check)
removed one build input from Toggle but broke both groups until
their dependency was explicit. Compare clean builds and optimized
downloads for a minimal Toggle app. Before changing the manifest,
run standalone native and Wasm builds for every feature and
include a feature that requires primitives as a control.

[M319](../TODOs.md#m319-optional-primitives) follows
[RFC 0174](rfcs/0174-optional-primitives.md) for the build comparison
and the checks required to change feature wiring.

### M319 results

With the workspace manifest, 71 of 102 component features can
skip `dioxus-shadcn-primitives`. The other 31 enable it automatically.
[Clean Toggle builds](rfcs/0174-optional-primitives.md#clean-builds)
compiled one fewer crate and changed the compressed download by
only four bytes.

### Next candidate for M320

In Chromium 149 emulate forced colors on `/components/toolbar`.
Move from Grid to Snap with Right. Grid remains pressed but has
no visible mark. Snap has keyboard focus but no outline. Compare
with [Toggle Group](rfcs/0173-forced-colors-choice-controls.md)
and check both actions and toggles, including Touch targets.

[M320](../TODOs.md#m320-toolbar-in-forced-colors) follows
[RFC 0175](rfcs/0175-toolbar-forced-colors.md) for the toolbar
and its source copy.

### M320 results

Toolbar actions and toggles show keyboard focus in forced colors.
Each pressed toggle keeps a separate mark below its label or icon.
The outline fits between adjacent controls with a 2 px gap.

### Next candidate for M321

In Chromium 149 emulate forced colors on `/components/checkbox`.
The checked Small and Default boxes and the mixed Select all box
look empty. Their `::before` masks have opacity 1 but the fill and
box both compute to white. Small receives keyboard focus without
an outline or shadow. Compare the Switch thumb, which uses system
button text color, and check mixed, checked and disabled states
with the keyboard and Touch.

[M321](../TODOs.md#m321-checkbox-in-forced-colors) follows
[RFC 0176](rfcs/0176-checkbox-forced-colors.md) for all three
sizes and both installation modes.

### Next candidate for M322

In Chromium 149 with forced colors active, focus the first enabled
field on the Input, Textarea, Native Select and File Input pages.
Each matches `:focus-visible` but loses the ring and has no outline.
Only the color of the 1 px border changes. Compare Switch, where the
keyboard outline remains visible. Check the default and styled paths,
invalid fields, user overrides and Touch sizes in both install modes.

[M322](../TODOs.md#m322-native-fields-in-forced-colors) follows
[RFC 0177](rfcs/0177-native-field-forced-colors.md) for the four
native controls and their copy templates.

### Next candidate for M323

In Chromium 149 with forced colors active press Arrow Down twice
on the Select fruit trigger. Banana is selected and Grape is active,
but the check mark and highlight blend into the menu. Repeat on
the Combobox search field. The active Dioxus row looks like its
neighbors. Neither control has a visible focus outline. The same
steps on the language picker leave Rust selected and Go active
with no visible distinction. The grouped Combobox loses the check
on Gemini 2.5 Pro. Check focus, selection and the active option
separately in both install modes.

[M323](../TODOs.md#m323-select-and-combobox-in-forced-colors) follows
[RFC 0178](rfcs/0178-select-combobox-forced-colors.md) for both
listboxes and the default search field.

### Next candidate for M324

Select reads keys before the first frame but initializes the
highlight one frame later. On the optimized M322 and M323 builds
focus the fruit trigger and press Arrow Down twice in quick
succession. In Chromium 149 the next value was Apple in 47 of 48
trials. Once the panel had settled, Grape followed Banana in all
16 trials. With multiple selection the early key stayed on Rust
in 48 of 48 trials. It should reach Go. Closing with Escape in
that same frame left `aria-activedescendant` pointing into the
hidden list in Chromium, Chrome and WebKit. Test the opening frame
directly and preserve the different initial behavior of Combobox.

[M324](../TODOs.md#m324-select-keys-before-the-first-frame) follows
[RFC 0179](rfcs/0179-select-opening-keys.md) for the early arrow
and dismissal paths in the shared listbox script.

### Next candidate for M325

In Chromium 149 with forced colors active, open the site's search
and press Arrow Down. The active descendant changes to Button Group,
but the row still looks like its neighbors. The same key in the
Command dialog points to Dialog with no visible row change. The
inline palette shows a return symbol next to Search, but none of
the three inputs has a visible focus outline. Check the clipped
edges, filtering, IME composition and focus return in both languages.

[M325](../TODOs.md#m325-command-in-forced-colors) follows
[RFC 0180](rfcs/0180-command-forced-colors.md) for the input and
the active option across these three surfaces.

### Next candidate for M326

In Chromium 149 with forced colors active, focus Search components
on the Input Group page and press Tab. Clear receives focus but
the group, input and button have no outline or shadow. The caret
disappears. In ordinary colors the group keeps its ring but clips
three sides of the button's ring. Check that the action and field
remain distinguishable, including focus return after clearing and
an invalid field with an addon.

[M326](../TODOs.md#m326-input-group-focus) follows
[RFC 0181](rfcs/0181-input-group-focus.md) for field and action
focus, addon placement and room to edit at large text sizes.

### Next candidate for M327

In Chromium 149 with forced colors active, Tab from Quantity to
Weight on the Number Input page. The selection moves to 2.5,
but neither field nor its group has a focus outline or shadow.
Check visibility when selection collapses, when the quantity
hits a bound and when a pointer activates a step button.
Keep the existing single Tab stop per spinbutton.

[M327](../TODOs.md#m327-number-input-focus) follows
[RFC 0182](rfcs/0182-number-input-focus.md) for keyboard focus
when stepping, forced colors and the Touch targets at both ends.

### Next candidate for M328

In Chromium 149 with forced colors, Tab between Blue and Green on
the Color Picker page. The border changes color but there is no
focus outline and both dots look white. The selected Blue button
looks like the other options once focus moves away. The hex input
also loses its ring. Check that focus, selection and the preview
and applied colors stay distinguishable in both palettes without
overriding system colors on the rest of the controls.

[M328](../TODOs.md#m328-color-picker-focus) follows
[RFC 0183](rfcs/0183-color-picker-focus.md) for keyboard focus,
selected presets, sample colors and standalone Touch swatches.

### Next candidate for M329

Open the Alert Dialog confirmation in Chromium 149 with forced
colors. Cancel gets focus. Press Tab to Delete, then Shift+Tab
to return. At 320 and 1366 px, neither button has an outline
or a shadow. Only Cancel has a border. On Delete the last clue
to keyboard focus disappears. Check both actions, the disabled
transfer action and focus return without changing the safe
initial focus or the confirmation rules.

[M329](../TODOs.md#m329-alert-dialog-focus) follows
[RFC 0184](rfcs/0184-alert-dialog-focus.md) for visible keyboard
focus, Touch targets and scrolling at large text sizes.

### Next candidate for M330

Open Rename project from the keyboard in Chromium 149 with forced
colors. Tab from the input to Save and then Close. Save has a 2 px
outline. Close has no outline or shadow and stays at 70% opacity.
At 1366 px its default target measures about 10 × 24 px. In the
Chinese Touch preview at 320 × 568 with double text the close
target overlaps the end of the title by 30 px. Check focus, title clearance
and short screens without changing form submission or Escape.

[M330](../TODOs.md#m330-dialog-close-focus) follows
[RFC 0185](rfcs/0185-dialog-close-focus.md) for Close, the share
header and keyboard access on short screens.

### Next candidate for M331

On the Sheet page, open Right with Enter and Tab from Done to Close.
In Chromium 149 forced colors the 9.77 × 24 px target has no outline
or shadow. All four sides show the same failure. At 320 × 568 in
Touch with 200% text, the right panel is 240 px wide. Its code sample
extends beyond the viewport and Close covers part of “Panel position”.
Check all four placements, the filter form and the existing fade
with both motion opt-outs.

[M331](../TODOs.md#m331-sheet-close-focus) follows
[RFC 0186](rfcs/0186-sheet-close-focus.md) for all four sides
and keyboard access to the filter form on short screens.

### Next candidate for M332

On the Drawer page open Set daily goal with Enter. Shift+Tab from
Decrease to Cancel. In Chromium 149 forced colors Cancel has no
outline or shadow. At 320 × 568 in Touch it is only 24 px tall.
At 200% text it overlaps “Move goal” and Increase starts at x = 339 px,
outside the screen. Check the default footer and the action list's
custom Cancel button, keeping draft cancellation and focus return.

[M332](../TODOs.md#m332-drawer-close-focus) follows
[RFC 0187](rfcs/0187-drawer-close-focus.md) for the footer, direct
Close and keyboard access to the goal controls and action list.

### Next candidate for M333

On the Toast page activate Archive message and Tab to Undo.
In Chromium 149 forced colors, at 320 × 568 in Touch with ordinary
or double text, the existing 1 px border changes color but there
is no outline or shadow. Check ToastAction and ToastClose separately.
Both demos currently use a ghost Button for the close icon. Preserve
the translated label, pause on focus, dismissal reason and focus
return on manual dismissal. Leave focus alone on timeout.

[M333](../TODOs.md#m333-toast-action-focus) follows
[RFC 0188](rfcs/0188-toast-action-focus.md) for both default
controls and the two translated examples.

### Next candidate for M334

On the Sonner page, press Enter on Error, Tab to Dismiss and press
Space. In Chromium 149 forced colors at 320 × 568 in Touch, Dismiss
has no outline or shadow. After dismissal focus lands on the body.
Both failures occur at ordinary and double text size. Check SonnerAction
and SonnerClose, the deployment example's retry path and focus after
manual dismissal. Preserve outside focus on timeout.

[M334](../TODOs.md#m334-sonner-action-focus) follows
[RFC 0189](rfcs/0189-sonner-action-focus.md) for the native controls,
the viewport and both translated examples.

### Next candidate for M335

In the Attachment states example, select Touch and press Enter
on Remove report.pdf. Focus moves to the next Remove button.
Tab through the remaining files to Restore files. Chromium 149
shows no outline or shadow on any of those buttons in forced
colors at 320 × 568 with ordinary or double text. Transitions
remain enabled under reduced motion. Check AttachmentAction and
AttachmentTrigger across the tinted states. Preserve the current
focus order on removal and restoration.

[M335](../TODOs.md#m335-attachment-action-focus) follows
[RFC 0190](rfcs/0190-attachment-action-focus.md) for the two buttons,
the tinted rows and the translated file list.

### Next candidate for M336

At 320 × 568, activate Home in the phone Dock. Tab to Search,
Inbox and Profile. In Chromium 149 with forced colors the four
buttons have no outline or shadow. The active bar turns white
on white. Color transitions remain enabled under reduced motion.
Both text sizes reproduce the problem. Check focus separately
from `aria-current`, including links, buttons and the fixed bar.

[M336](../TODOs.md#m336-dock-item-focus) follows
[RFC 0191](rfcs/0191-dock-item-focus.md) for the item outline,
current page marker and bottom safe area.

### Next candidate for M337

At 320 × 568, focus the horizontal lists on the English Stat
page and press ArrowRight. In Chromium 149 with forced colors,
both lists scroll but show neither an outline nor a shadow.
At double text the 204 px viewport moves by one column in each
list. Check the keyboard stop, focus on the nested actions and
the vertical list's existing tab order from [M269](rfcs/0124-stat.md).

[M337](../TODOs.md#m337-stat-group-focus) follows
[RFC 0192](rfcs/0192-stat-group-focus.md) for horizontal list
focus and the handoff to nested actions.

### Next candidate for M338

Open Rating at 320 × 568 with forced colors in Chromium 149.
Select the third star in Product quality with Space, then press
ArrowRight. The fourth radio receives focus and the score reads
4 / 5, but the stars and focus indicator disappear in both
palettes. Check the five and ten star controls, the read-only
average and the existing Touch targets.

[M338](../TODOs.md#m338-rating-contrast) follows
[RFC 0193](rfcs/0193-rating-contrast.md) for solid and hollow stars
and a focus indicator that survives forced colors.

### Next candidate for M339

At 320 × 568, open Menu in Chromium 149 with forced colors.
From Setup, press Tab twice. Themes and then UI kit receive
keyboard focus without an outline or shadow. The current page
loses its accent background and the UI kit chevron blends into
the canvas. Its transition still lasts 150 ms with reduced
motion. Check the current item, focus, expanded state and
motion preferences separately.

[M339](../TODOs.md#m339-menu-focus) follows
[RFC 0194](rfcs/0194-menu-focus.md) for independent focus,
current page and disclosure indicators.

### Next candidate for M340

Open the collapsible Sidebar example at 320 × 640 in Chromium
149 with forced colors. Tab to Toggle sidebar, press Enter and
then Escape. Focus returns to the trigger, but the browser drops
the shadow and the trigger disables its outline. At 1366 px the
same trigger has no visible keyboard focus. Its color transition
still lasts 150 ms with reduced motion. Check both sidebar
examples and keep the [M296](rfcs/0151-sidebar-preview-reflow.md)
focus return and Touch behavior.

[M340](../TODOs.md#m340-sidebar-focus) follows
[RFC 0195](rfcs/0195-sidebar-focus.md) for Sidebar keyboard focus,
current page visibility, Touch corners and motion preferences.

### Next candidate for M341

At 320 × 640 in Chromium 149, enable forced colors and reduced
motion on Calendar. Press ArrowRight on October 15. The 16th takes
focus while the 15th stays selected. Both look like ordinary dates
and the color transition still takes 150 ms. Tab to the second wheel
column. Its outline and shadow also compute to `none` in both forced
palettes. Check the shared Calendar controls, including grids inside
pickers, without losing the [narrow layout](#calendar-reflow).

[M341](../TODOs.md#m341-calendar-focus) follows
[RFC 0196](rfcs/0196-calendar-focus.md) for Calendar focus, date
selection and motion preferences across the shared controls.

### Next candidate for M342

In Chromium 149 at 320 × 640, enable dark forced colors and
reduced motion. Open both Date Picker examples and the meeting
Date Time Picker with Enter. The calendar shows a focus outline.
Press Escape. Focus returns to each opener, but its outline and
shadow both compute to `none`. The 150 ms color transition also
remains enabled. Type `02/29/2028` and then `02/29/2027`. The
invalid date sets `aria-invalid` but keeps the same border color
as the valid one in both forced palettes. Check these states and
the localized month buttons without changing dialog placement
or [Calendar focus](rfcs/0196-calendar-focus.md).

[M342](../TODOs.md#m342-date-picker-focus) follows
[RFC 0197](rfcs/0197-date-picker-focus.md) for both picker features
and their four bilingual examples.

### Next candidate for M343

In the typed Date Picker, enter `02/29/2028` followed by
`02/29/2027`. The calendar still opens on the last valid date.
Press Enter to choose it again. The field keeps the invalid
draft. In the wheel example try `2028-02-29 18:07`, change the
year to 2027 and click the selected day. The same issue appears
in Chrome 159 and WebKit 26.5 in both languages. A different
selection updates both fields correctly.

Make an explicit pick replace the draft even if the selected
value is unchanged. Keep the draft when browsing, pressing Escape
or switching languages. Preserve [typed input](rfcs/0064-typed-date-input.md)
and verify both installation paths on 0.11.0.

[M343](../TODOs.md#m343-picker-reselection) follows
[RFC 0198](rfcs/0198-picker-reselection.md) for both typed examples.

### Next candidate for M344

At 320 × 320 on the English Hover Card page in Chromium 149, set
the root font size to 200%, turn on forced colors and center the
profile link. Focus it, then press Tab. The panel receives focus
as a scroll container. End scrolls it 24 px, yet both outline
and shadow compute to `none` in either forced palette. At 100%,
Tab goes directly to Project details. Preserve that path and
check the link and summary contrast in Pastel.

[M344](../TODOs.md#m344-hover-card-focus) follows
[RFC 0199](rfcs/0199-hover-card-focus.md) for the panel and profile example.

### Next candidate for M345

In the two Breadcrumb examples, select Pastel and tab through
the six links. At 375 × 660 in Chromium 149, the top edge of
every outline measures 1.37:1 against the adjacent background
in both languages. With reduced motion enabled the links still
transition colors for 150 ms, including the outline color.

At 320 × 568, tap the nine points around each link's center
in both languages. Out of 108 simulated taps in Pastel, 26 miss
in Chrome 159 and 14 in WebKit 26.5. With the system theme all
108 reach their links in each browser. The corner radius changes
from 12 px to 4 px while the minimum target stays 48 × 44 px.

Check the default `BreadcrumbLink` and the styles the examples
supply. Keep the six destinations, the three trail names and
the wrapping at double text. Test both motion preferences,
forced colors and custom focus colors in both install modes.

[M345](../TODOs.md#m345-breadcrumb-link-focus) follows
[RFC 0200](rfcs/0200-breadcrumb-link-focus.md) for Breadcrumb links.

### Next candidate for M346

At 375 × 660 in Chromium 149 select Pastel. In Avatar focus Hide
photo. In Tooltip focus Copy link, deny clipboard writes, activate
the button and Tab to the read-only address. In Context Menu
focus File actions and Canvas actions. In both languages the
middle of each left outline measures 1.37:1 against the background
6 px to its left. These five controls in four examples supply
their own `focus-visible:outline-ring`.

Check their contrast, keyboard return and custom focus color in
both installation modes. Preserve the photo fallback, clipboard
retry, outside press and the two menus' touch behavior.

[M346](../TODOs.md#m346-example-control-focus) follows
[RFC 0201](rfcs/0201-example-control-focus.md) for the five outlines.

### Next candidate for M347

At 320 × 568 and 200% text, center the Canvas actions button,
open the menu and tap the same point. The first item covers the
button. At 320 × 380 the file menu also covers its button. Both
examples put the menu at the center of the button plus 36 px,
then the viewport clamp shifts tall menus back onto the button.

Keep the visible 12 px gap and let the menu scroll on the roomier
side. Check both installation paths including 0.11.0. Keep the
existing coordinates on Shift+F10 and right-click. Test submenu
navigation, Home and End, outside presses and repeated taps.

[M347](../TODOs.md#m347-context-menu-button-clearance) follows
[RFC 0202](rfcs/0202-context-menu-button-clearance.md) for both menus.

### Next candidate for M348

At 375 × 660 in Chromium 149, select Pastel. Focus the Dependencies
disclosure below the Avatar, Tooltip or Context Menu preview. The
left edge measures 1.37:1 against the adjacent background in both
languages. All examples share this control in `site/src/pages.rs`.
The search field in `combobox_search` and the scrollable region
in `table_striped` also measure 1.37:1.

Check both states of the disclosure, keyboard access to the copy
buttons in both installation modes and the effect of switching
languages. Check forced colors, search and horizontal scrolling
before changing the two example rings.

[M348](../TODOs.md#m348-example-installation-focus) follows
[RFC 0203](rfcs/0203-example-installation-focus.md).

### Next candidate for M349

At 375 × 660 with Pastel, focus Filter commands in Command and
Choose files in the File Input dropzone. The outer indicators
on the palette and label measure 1.37:1 against their surroundings
in English and Chinese. Both use `focus-within`. The file input
itself is transparent. Check the visible parent during keyboard
navigation, selection, disable and re-enable. Preserve command
highlighting, file validation and the forced colors indicators.
Run copied examples with both installation paths and 0.11.0.

[M349](../TODOs.md#m349-example-container-focus) follows
[RFC 0204](rfcs/0204-example-container-focus.md).

### Next candidate for M350

Start with the normal Input and Textarea primitives and their CLI
templates. The email and message examples supply no focus classes.
In Chromium 149 at 375 × 660, focus `#input-states-email` and
`#textarea-basic-message` in each preset. Sample the middle of the
left ring against the background 6 px away. Both fields fell below
3:1 in 11 of 33 presets in each language. The minimum was 1.37:1
in Pastel. Applying `--dxui-focus: var(--foreground)` just to the
fields raised the minimum to 5.45:1. The invalid email already
measured 5.17:1 on Pastel.

Check Default, Ghost and Soft, destructive states, caller overrides,
forced colors, scoped CSS and copied apps before changing defaults.
Keep the palette tokens available to custom themes. Recheck Select,
Native Select and the grouped Combobox next. All three also measured
1.37:1 on Pastel. Distinguish development defaults from what users
can copy with the published 0.11.0 crate and CLI.

[M350](../TODOs.md#m350-text-field-focus) follows
[RFC 0205](rfcs/0205-text-field-focus.md).

### Next candidate for M351

Keep the focused field in view on the Input and Textarea pages.
At 320 × 568 with 200% text and Touch, center Message, Tab to the
two other fields and reverse with Shift+Tab. In Chrome 159 the
compact note extends 84 px below the viewport. On the way back
the sticky header hides 66 px of the same field. Changing only
scroll margins still clips fields in Chrome and WebKit.

Test the existing site focus handler with the header height
and a 4 px allowance for the forced outline. Do not fight native
scrolling on an editor taller than the usable viewport. Keep
the library and the standalone examples independent of the site
header. Resume the Select, Native Select and Combobox checks
after this.

[M351](../TODOs.md#m351-text-field-visibility) follows
[RFC 0206](rfcs/0206-text-field-visibility.md).

### Next candidate for M352

Measure keyboard focus on Select, Native Select and Combobox.
In Chromium 149 at 375 × 660, focus `#select-basic-trigger`,
`#native-select-basic` and `#combobox-groups-trigger` in each
preset. Compare the left edge with the background 6 px away.
All three fell below 3:1 in 11 of 33 presets per language.
Pastel measured 1.37:1. Setting `--dxui-focus: var(--foreground)`
on each control raised the minimum to 5.45:1 in Valentine.

Check the independent CLI templates and scoped CSS, including
ComboboxInput without example overrides. Keep the Native Select
outline for WebKit, invalid colors and the active option distinct.
Verify disabled options, selection, focus after closing, both
forced palettes and both published 0.11.0 installation paths.

[M352](../TODOs.md#m352-selection-field-focus) follows
[RFC 0207](rfcs/0207-selection-field-focus.md).

### Next candidate for M353

Check the inset focus outline on CommandInput. At 375 × 660,
use Enter on `#site-search` and the Command dialog example.
Compare the first two pixels inside the left edge with the
background 6 px inside the field. In Chromium 149 both dialogs
fall below 3:1 in 11 of 33 presets in each language. Pastel
measures 1.37:1. Setting `--dxui-focus: var(--foreground)`
raises the minimum to 5.45:1 and Pastel to 18.10:1.

Keep the inline palette's outer ring and transparent input
outline. Check the independent template and the published
0.11.0 dialog, including composition, keyboard selection,
clipboard denial, dismissal and focus return in both languages.

[M353](../TODOs.md#m353-command-input-focus) follows
[RFC 0208](rfcs/0208-command-input-focus.md).

### Next candidate for M354

Check the normal focus rings on FileInput and TagsInput. In
Chromium 149 at 375 × 660, focus `#file-input-documents` and
`#tags-input-topics`. Compare the two pixels outside the left
border with the background 6 px away. For TagsInput measure
the parent of the input. Each example falls below 3:1 in 11
of 33 presets per language. Setting the ring color to the theme
foreground raises the minimum from 1.37:1 to 5.45:1.
WebKit 26.5 reproduced the Chromium readings for Pastel, Black
and Valentine in both languages.

Keep invalid and remove-button indicators distinct. Check the
native file selector in WebKit, keyboard removal, composition,
forced colors, RTL and both 0.11.0 installation modes. The
dropzone already draws an outline on its label. Verify it
remains a single indicator.

[M354](../TODOs.md#m354-file-and-tag-input-focus) follows
[RFC 0209](rfcs/0209-file-and-tag-input-focus.md).

### Next candidate for M355

Keep focus in TagsInput after keyboard removal. Type `draft` into
`#tags-input-topics`, move back to the last remove button with
Shift+Tab (Shift+Option+Tab in macOS WebKit) and press Space or
Enter. The draft survives but focus lands on `body` in all eight
cases across English, Chinese, Chrome 159 and WebKit 26.5. Tab
then moves to the editor in Chrome and the remaining button in
WebKit. Backspace in the editor keeps focus.

Test the first, middle and final tag. Check that a parent rejecting
a removal or moving focus elsewhere stays in control. Preserve the
draft, composition and pointer behavior. Verify the independent
template without adding a script dependency.

[M355](../TODOs.md#m355-tag-removal-focus) follows
[RFC 0210](rfcs/0210-tag-removal-focus.md).

### Next candidate for M356

Check Input OTP focus. At 375 × 660 in Pastel, compare
screenshots of the group with 6 px of surrounding space before and
after Tab into `#input-otp-basic`. For empty, partial and complete
codes, the 12 pairs in normal colors were identical in Chrome 159
and WebKit 26.5 across both languages. The highlighted digit shows
the next position even without focus. A trial 2 px group outline
changed all 12 pairs.

In Chrome 159 on M355, repeat the three values in light forced
colors in English and dark forced colors in Chinese. The screenshots
differ, but only 47 to 128 pixels change and each RGB channel moves
by at most one level out of 255. With the trial outline and a 2 px
offset, 1,476 pixels per image change by more than 100 levels.
Check the perimeter contrast and bounds directly. A difference
between PNG files alone would pass the invisible state.

[M356](../TODOs.md#m356-input-otp-focus) follows
[RFC 0211](rfcs/0211-input-otp-focus.md).

### Next candidate for M357

Make the native selection visible in Input OTP. In the Pastel
preview at 375 × 660 enter `1234`, leave with Shift+Tab and
return with Tab. Press ArrowRight, then Shift+ArrowLeft. Include
Option for Tab in macOS WebKit. The selected range goes from
`0..4` to `4..4` to `3..4`. Slot 4 stays highlighted throughout.
In Chrome 159 and WebKit 26.5 the three focused screenshots
differ by at most one RGB level in English and Chinese.

Typing `9` on return replaces the entire code. After the two
arrow commands it produces `1239`. Compare the selected digits
in those two states and with a collapsed caret. Keep native
replacement, paste, Backspace and the single tab stop. Check
forced colors and text mode with a non-BMP letter, since the
input reports UTF-16 offsets and slots count Unicode scalars.

[M357](../TODOs.md#m357-input-otp-selection) follows
[RFC 0212](rfcs/0212-input-otp-selection.md).

### Next candidate for M358

Show where a collapsed caret will insert the next character in
Input OTP. In the Pastel example enter `1234` and compare the end
position with the position after ArrowLeft. In Chrome 159 and
WebKit 26.5 the screenshots differ by at most one RGB level in
either language. The first empty slot stays active at index 4.
Typing `9` yields `12349` at the end and `12394` after ArrowLeft.
Backspace from the latter position before typing removes `3`.

Use the native position. Keep the selection highlight for ranges,
leave the slot ring independent of focus, and check the start,
middle and both sides of the last character of a full code.
Compare LTR and RTL, forced colors and a two-unit letter in text
mode. Preserve the single tab stop and the unchanged SSR markup
for a blurred input.

[M358](../TODOs.md#m358-input-otp-caret) follows
[RFC 0213](rfcs/0213-input-otp-caret.md).

### Next candidate for M359

Preserve the native insertion point when cleaning a code. In the
Input OTP example, place the caret before `3` in `1234`. Type `-`
then `9`. Chrome 159 and WebKit 26.5 produce `12349`. Dropping
the rejected character moves the caret from offset 2 to 4.
Pasting `5-` at the same position followed by `9` gives `125349`,
while inserting `5` and `9` gives `125934`.

Keep the existing filtering and length limit. Check middle edits,
replacement, truncation and text mode with a non-BMP letter.
Preserve the direction of any surviving selection.

[M359](../TODOs.md#m359-input-otp-filtered-edits) follows
[RFC 0214](rfcs/0214-input-otp-filtered-edits.md).

### Next candidate for M360

Check pointer placement in Input OTP. At 375 × 660, select Touch
and enter `123456`. Blur before pressing the center of each slot.
All 96 clicks and taps focused the field across Chrome 159 and
WebKit 26.5, English and Chinese, LTR and RTL. All 80 presses on
slots 2 through 6 placed the caret at offset 6. The transparent
input lays out text differently from the visible digits.

Try both halves of each digit, the separator and trailing empty
slots. Compare native offsets and the next edit to the intended
logical boundary. Include non-BMP letters, RTL and double text.
Preserve keyboard and label focus, drag selection, long presses
and the native mobile keyboard. Keep the single input and avoid
measuring slot geometry on every keystroke.

[M360](../TODOs.md#m360-input-otp-and-release-review) follows
[RFC 0215](rfcs/0215-input-otp-pointer.md) and closes the review
of the component library and site before integration.

### M360 release review

Two issues surfaced while reviewing the integrated build.

1. Chrome 159 clips the bottom of the English and Chinese theme names.
   A 32 px select inherits 8 px of padding on each side vertically,
   leaving 14 px for a 17 px line. Reduce the header override to 4 px,
   preserve the native picker and verify the available line height
   against a measured text sample in both languages.
2. In a temporary workspace, `dxui init --crate --scoped` accepts
   `0.11.0` but rejects the identical source with `0.12.0` metadata.
   Test the candidate layout with the same module validation and keep
   rejecting unknown versions and malformed gates before writing CSS.
   Preserve existing `0.11` users and leave package versions unchanged.

#### Selective delivery

`npm run verify:delivery` built each isolated consumer twice on
Rust 1.101.0 with wasm-bindgen 0.2.129, Binaryen 134 and esbuild
0.25.9. The repeated optimized JS and Wasm gzip sizes matched exactly.

| Consumer | Combined gzip bytes | Change |
| --- | ---: | ---: |
| Native button | 151,999 | baseline |
| Native button with Button enabled | 151,999 | 0 |
| Styled Button | 211,255 | +59,256 over native |
| Styled Button with Dialog enabled | 211,306 | +51 over Button |
| Styled Button with all 102 features | 211,314 | +59 over Button |
| Copied Button | 210,709 | −546 from crate Button |
| Button and rendered Swap | 213,898 | +2,643 over Button |
| Button and rendered Dialog | 242,708 | +31,453 over Button |

The comparable clickable controls differ by 35,688 gzip bytes.
Unused features cost little at runtime in this fixture. Keep feature
lists small to avoid compiling unrelated modules. The first component
still carries shared costs. Of 125,879 copied source bytes, 104,355
belong to the merge table. That file is shared across copies.

With app scanning off, CSS drops from 20,000 gzip bytes for a broad
scan to 4,574 for Button and density, or 4,515 for the copied sources.
Use `dxui init --crate --scoped` for default builds and refresh it after
feature changes. A Cargo feature alone cannot narrow a broad CSS scan.

#### Experience

The home page lets a reader change a real form and jump to its
installation steps. Both source and crate examples keep their state
when switching language. A narrow code block can scroll inside the
page, with Copy above the text. The theme guide makes density, corners,
raised surfaces and reduced motion visible on one live draft. Keep
raised styling optional so existing screens retain their spacing.

`npm run verify:browser-local` covered 102 rendered previews and 62
interaction fixtures. `verify:visual` passed 33 presets plus light and
dark and 234 touch points in both directions combined. `verify:controls`
passed in crate and copied apps. `verify:motion` passed in Chromium 149
and WebKit 26.5, including interrupted transitions, nested focus,
dialog reopening, reduced motion and cleanup of 13 decorative animations.
Keep the existing CSS recipes and lifecycle handling for this release.
The [motion criteria](#motion-demand) still apply to a separate engine.

The full `verify:site` review covered 117 routes, 182 live examples,
both languages at 320 and 375 px, and all 33 presets on 11 pages.
Visual inspection covered Home, Installation, Button, Dialog, Input OTP,
Theming and Dashboard. The theme label regression failed at 320 px on
the earlier build. Chrome now has 22 px for a 17 px English line or a
20 px Chinese line. Both languages fit at 100% and 200% in Chrome 159
and WebKit 26.5. The updated Pages build passed the static routes and
404 checks and weighs 1,856,833 bytes of gzip JS, Wasm and CSS.
That is the complete catalog. A consumer using Button alone does not
download it. The static shell still starts in English before mount.

#### Scoped setup

The CLI accepts the same validated layout on the 0.11 and 0.12 lines.
In an isolated copy of the real workspace crates, Button alone selected
`button.rs` and `density.rs` on both versions. `dxui doctor` reported a
current scoped scan. The setup test rejects a missing module layout on
0.12 and preserves the stylesheet after rejecting a simulated 0.13.
All 14 setup tests also passed with temporary 0.12.0 package metadata.

With app discovery enabled, `npm run verify:scoped-css` compared 279
elements in 27 fixtures. Button with Touch density and an override
used 5,129 gzip bytes of CSS scoped and 20,086 broad. Input OTP used
4,449 scoped and 20,071 broad. The mixed Button and copied Login
fixture used 6,807 scoped and 20,103 broad.

#### Version recommendation

The unversioned changes passed `npm run verify:release` locally
with a warm cache, including 812 workspace tests, 102 individual
feature checks, the generated source fixture, 136 IDs on three
requests, 27 localized pairs after reordering, 62 strict CSP
interactions and all three library API comparisons with `v0.11.0`.
Formatting, all-target Clippy with warnings denied and the four
package checks on Rust 1.88 also passed. The build still reports
the dx 0.7.12 and Dioxus 0.7.10 patch mismatch. Cargo flags
`block` 0.1.6 for future incompatibility on macOS.

Target `0.12.0` for the four crates together on Dioxus 0.7.10.
The CLI adds explicit setup modes, scoped scanning and diagnostics.
Raised surfaces and motion preferences add opt-in styling. Some class
helpers return different utility strings. Dashboard and Landing source
copies add an embedding prop. These changes exceed the
[patch policy](release.md#versioning-policy) even when the public Rust
API passes the comparison with `v0.11.0`.

In a temporary workspace containing the four crates, the candidate
version, internal dependency requirements and crate README references
were updated together. `cargo package --workspace --offline` built
and verified all four archives. This rehearsal used the local Cargo
cache. A fresh Button and Input OTP consumer used the extracted
crate sources through local Cargo patches. Another used the candidate
CLI's copied modules. Both rendered four slots on the server, checked
for Wasm and passed `dxui doctor`. These local checks do not reserve
a version or publish anything.

Before tagging, update the workspace version, dependency requirements,
lockfile, installation snippets, generated catalogs, plugin metadata
and release notes together. Separate the published quick starts from
development-only instructions. Re-run the gate on that versioned tree
and run `cargo publish --workspace --dry-run` against the registry.
After publication verify fresh crate and copy consumers from crates.io.
Keep the [migration and rollback steps](#migration-and-rollback) with
the release. Native mobile input, screen readers and physical touch
devices still need separate verification.

## Fields and themes

[M237](../TODOs.md#m237-raised-fields-and-theme-preview) extends the
opt-in finish to four more form components. The [theme guide](rfcs/0093-raised-fields-and-theme-preview.md)
lets users compare presets on a live form and copy the selected settings.

## Visual catalog after PR 41

[M236](../TODOs.md#m236-site-showcase) gives the live settings preview
the full home page, adds visual browsing for all 102 components and
shares one install choice across examples. [RFC 0092](rfcs/0092-site-showcase.md)
keeps the redesign inside the site and preserves per-example installation.

## Component experience after 0.10.1

The planning baseline is `v0.10.1` on Dioxus 0.7. The development branch
includes `v0.11.0` and the [M228–M235 changes](../TODOs.md#m228-through-m235).
Release numbers, a Dioxus upgrade and the 1.0 candidate schedule remain
separate decisions.

A useful end-to-end test is a developer finding Dialog, trying a form and
installing it in a fresh app. They can start with the bare component,
add the controls the form uses, customize its appearance and disable motion.
They can see which files and bytes each choice adds. Use the same task for
both Cargo features and local source ownership.

| Order | Outcome | Proof | Design |
| --- | --- | --- | --- |
| M228 | Controls work with real input and repeated mounting | No timer left on navigation, unique localized IDs, intact color drafts and usable Touch targets | [Behavior](rfcs/0089-control-behavior-and-visual-design.md), [lifecycle](rfcs/0090-motion-and-lifecycle.md) |
| M229 | Every example installs on its own | Each displayed recipe compiles in isolation in both modes | [Examples](rfcs/0087-installable-examples.md) |
| M230 | Site interactions and checks are dependable | Settled contrast, strict CSP, keyboard skip, narrow layouts and block accessibility | [Site](rfcs/0091-component-site.md) |
| M231 | Users can account for the code they import | Paired release builds, a smaller scoped CSS fixture and safe CLI diagnostics | [Delivery](rfcs/0088-selective-delivery.md) |
| M232 | The default and the proposed finish can be evaluated side by side | Settings, toolbar and validation states reviewed under the same content, sizes and themes | [Visual design](rfcs/0089-control-behavior-and-visual-design.md) |
| M233 | Motion works as an enhancement | Same outcome with motion on, off, interrupted and unsupported | [Motion](rfcs/0090-motion-and-lifecycle.md) |
| M234 | Readers can find, try and share components | Bilingual keyboard search, working home example, preview-first pages and useful static links | [Site](rfcs/0091-component-site.md) |
| M235 | Verify the complete journey | Built Pages artifact and clean consumer apps pass, with cost and compatibility evidence | [Acceptance tasks](../TODOs.md#m235-end-to-end-verification) |

Keep the existing division of responsibilities. Pure primitives describe
behavior, styled components own Dioxus state and interaction, the CLI resolves
copy dependencies, and the site owns example composition. Preserve source
parity, semantic class overrides, SSR and CSP. Start with opt-in visual and
CSS changes so existing consumers can compare or roll back independently.

### M235 adoption results

The 2026-12-27 checks use the local crate and CLI, the workspace lockfile
and Dioxus 0.7.10. For reproduction see [consumer projects](quality-gates.md#isolated-site-examples),
[delivery](quality-gates.md#selective-delivery) and the [Pages checks](quality-gates.md#ci-plan).
CLI 0.11.0 supports automatic detection through `dxui init`.
Use CLI 0.12 for `doctor` and explicit initialization modes.

`npm run verify:delivery` linked ten Web apps twice. The numbers below
sum optimized WASM and JS gzip bytes, excluding CSS. Both builds agreed.

| Web app | Gzip bytes | Change from crate Button |
| --- | ---: | ---: |
| Button from the crate | 211,227 | 0 |
| Button copied locally | 210,652 | −575 |
| Button with Dialog enabled but unused | 211,280 | +53 |
| Button with all 102 features enabled | 211,275 | +48 |
| Button and a rendered Swap | 213,744 | +2,517 |
| Button and a rendered Dialog | 242,208 | +30,981 |

In this fixture, unused features retained only tens of bytes. A clickable
Button still cost 35,633 bytes over its native clickable control. Source
ownership also has a maintenance cost. The six copied UI files totalled
125,757 bytes, including 104,355 for the shared class table.

`npm run verify:scoped-css` preserved computed styles with the app's
own classes in the scan. For Button the compressed stylesheet fell
from 16,226 to 4,969 bytes (69%). The interactive fixture went from
16,201 to 5,794 bytes and the mixed source and crate fixture went
from 16,242 to 6,581 bytes. Recheck the actual app after switching scans.

Eight fresh Web apps passed in Chromium 149. Each installation mode
ran the Dialog form and the Data Table both as copied and with app
overrides. English and Chinese clipboard contents matched before the
edits. The 13 px input radius and 19 px horizontal padding survived
Nord and Dracula. The first Data Table run left nine color transitions
enabled under reduced motion. With the [component fix](rfcs/0087-installable-examples.md#m235-consumer-check),
all nine honor both preferences. Save, focus return, sorting, filtering
and selection passed with motion disabled.

`npm run verify:release` passed locally in 4 min 29 s with a populated
cache. It covered 684 workspace tests including template parity, all
102 features individually, generated fixtures, 59 strict CSP interactions
and fullstack hydration (135 IDs across three requests and 27 localized
pairs through reorder). The three library crates passed the API comparison
with `v0.11.0`. The check makes no publication or deployment.

Outside that aggregate, `npm run verify:controls` passed in the crate and
copied app. `npm run verify:motion` passed in Chromium 149 and Playwright
WebKit 26.5, including rapid toggles, nested Dialog focus and cancellation.
`npm run verify:visual` covered light, dark, 33 presets and 13 Touch controls
at nine tap points each in both writing directions.

### Remaining limits

- Browser tests cover Chromium and selected Playwright WebKit scenarios.
  Search uses synthetic IME events. Physical keyboards and IMEs on mobile
  still need a device pass. The static route text is English until mount.
- The earlier [native run](rfcs/0090-motion-and-lifecycle.md) passed on
  macOS. The iOS 27 simulator stopped in UIKit before the app mounted,
  and the test machine had no Android emulator. Neither platform has a
  passing interaction result for the new screens.
- In 0.11.0 Soft hover measured 4.21:1 on Valentine. Use the
  [published workaround](components/button.md#api-surface) or
  the [development defaults](rfcs/0131-buttons.md#button-results).
  Partial utility overlaps and unclassified
  values still have [override limits](rfcs/0076-user-class-overrides.md).
- The pinned `dx` 0.7.12 CLI reports a patch mismatch with Dioxus 0.7.10.
  The tested builds exited successfully. [Main CI](https://github.com/dioxuspress/dioxus-ui/actions/runs/52031510121)
  and [Pages](https://github.com/dioxuspress/dioxus-ui/actions/runs/52031510124)
  passed for `c2cc77b6`. The deployed site served Home and Dialog, returned
  404 for a missing page and passed the Dialog and Chinese search smoke test.

### Migration and rollback

1. Keep the existing feature list when updating the crate. Use the full
   example dependencies for a complete form. Refresh Tailwind discovery
   after a path, version or feature change. For a default build, try
   `dxui init --crate --scoped` and check `dxui doctor`. To return to a
   broad scan, run `dxui init --crate` and recompile CSS.
2. For local sources, save the existing files and inspect `dxui diff`.
   Merge template changes with local edits. Take `class_merge.rs` and
   `class_merge_table.rs` from the same revision. For reduced motion in
   the two sample apps, include Input, Checkbox and DataTableRow as well
   as Button and Dialog. Rebuild Tailwind. See [the change log](../CHANGELOG.md#0120---2026-12-31)
   for direct calls to the two blocks with new embedding props.
3. Enable raised surfaces explicitly. Remove `data-dxui-surface="raised"`
   to return to the default finish. Use `data-dxui-motion="off"` on a
   container to suppress supported transitions in its subtree. System
   reduced motion continues to take precedence.
4. For a full rollback, restore the app's saved manifest, lockfile, copied
   modules and CSS input together. Recompile CSS and repeat the affected
   browser journey. A site rollback can use the previous verified Pages
   directory independently of any crate release.

### Motion demand

M233 kept the entrance fade as a [CSS recipe](rfcs/0090-motion-and-lifecycle.md#fade-decision)
in two screens. The examples only share styling. A concrete
request or the [block criteria](rfcs/0082-blocks-and-block-driven-components.md#when-a-block-adds-a-component)
can justify a separate component proposal. Use this issue query from the
repository to reopen the discussion. Review each match for a real use case.

```bash
matches=$(gh issue list --state all --limit 1000 --json number,title,body \
  --jq '.[] | select([.title, .body] | join(" ") | test("\\b(animations?|motion|springs?|FLIP)\\b|动画|动效|弹簧"; "i")) | [.number, .title] | @tsv') &&
  test -n "$matches" && printf '%s\n' "$matches"
```

An empty result is meaningful only after a successful query. A request
justifies an experiment. A dependency still needs a reproducible interaction
that the CSS design cannot deliver and measured costs from M231. Keep
unrelated code out of the Button fixture.

## Earlier roadmap

Stages 0 to 10 are [archived](archive/roadmap-20261006-stages-0-10.md).
The dated measurements and original release targets below preserve the
reasoning behind the 1.0 criteria. In particular, `v0.7.0` has already shipped
on the Dioxus 0.7 line. The old Stage 14 version and Stage 15 tag condition
are historical and cannot authorize an upgrade or a release. See the
[changelog](../CHANGELOG.md) for shipped versions.

## Completed Stages

| Stage | Release | Result |
| --- | --- | --- |
| 0 to 5 | 0.1.0 | Workspace, CLI, registry, styled components, primitives, crate mode |
| 6 | 0.1.0 | Component site with live examples, theming guide, and API notes |
| 7 | 0.1.0 | Keyboard, focus, placement, dismissal, and live regions, verified in a browser |
| 8 | 0.2.0 | 33 theme presets, status variants, daisyUI components |
| 9 | 0.3.0 | Menus with submenus, scroll lock, Theme Controller, blocks, template parity |
| 10 | 0.4.0 to 0.4.2 | Helper templates, warning-free copies, `dxui diff`, render-scoped element ids |
| 13a | 0.6.4 to 0.6.6 | Eight more blocks, Tree, File Dropzone, copied calendar helpers, Context Menu from Shift+F10 (RFC 0082) |

## What 1.0 Means

1.0 promises that the public API of every crate and the source-copy templates
stay compatible within the 1.x series. Before making that promise, the API
must be the one the project wants to keep, and someone outside the project
must have used it. Measured on 2026-10-06 at `v0.4.2`:

- **Ergonomics.** Stateful components are fully controlled and their parts
  do not share state. A Select needs `open` passed twice, an `anchor_id`
  matched to the trigger id by hand, and `selected` computed per item; Tabs
  need `active` computed per trigger and per panel. 25 crate modules take
  `open: bool` and 25 take per-part `active`, `selected`, `checked`, or
  `pressed`.
- **Overrides.** A user class does not win by position (RFC 0076).
- **Density.** `UiDensity` is public and the design names it the platform
  strategy, but only Button uses it, 1 of 82 components.
- **Surface.** About 1,484 public items in `dioxus-shadcn` and 294 in
  `dioxus-shadcn-primitives`, some of them re-exported, so a primitives
  change can break the styled crate.
- **Dependency.** Props use Dioxus types such as `Element` and
  `EventHandler`, so moving from Dioxus 0.7 to 0.8 is a breaking change here.
  Dioxus 0.8 is at `0.8.0-alpha.1`.
- **Users.** 18 to 30 downloads per crate and no issues: no outside
  evidence yet that the API works for anyone else.

## Stage 11: 0.4.x Crate-Mode Setup and Theme Marks

Goal: fix the non-breaking defects found in the 0.4.2 review.

Deliverables:

- `dxui` writes and refreshes the crate's `@source` line from
  `cargo metadata`, so a crate upgrade cannot leave Tailwind scanning the
  previous version's source
- known limitations that match the release: the Checkbox mark limitation
  was stale, since the marks have followed `--primary-foreground` since 0.2.0

Exit criteria:

- a crate-mode app that bumps `dioxus-shadcn` gets the new path from one
  `dxui` command, which replaces the stale path
- the browser check and the preset contrast gate cover the Checkbox marks

## Stage 12: 0.5.0 Overrides, Owned State, and Density

Goal: make the component API the one 1.0 keeps. Every change here is
breaking and lands in one minor release with migration notes.

Deliverables:

- user classes that win by position, never removing a style they do not
  replace ([RFC 0076](rfcs/0076-user-class-overrides.md))
- compound components whose root owns state and shares it with its parts
  through context: uncontrolled with a default value, controlled with a
  value and a change callback, and element ids and anchors linked
  automatically; designed in an RFC on Select and Tabs before it spreads
- a measured decision on density: implemented through context for the
  interactive components, or removed from the public API

Exit criteria:

- the RFC 0076 ground-truth gate and browser check pass in the release gate
- the Select and Tabs doc examples need no hand-matched ids and no per-item
  state, and the site and every block use the new API
- the density decision records the touch target sizes it was based on
- 0.5.0 release notes list each breaking change with a migration note

## Stage 13: 0.6.0 Public Surface

Goal: commit to only the API users need.

Deliverables:

- an audit of every public item, kept or made `pub(crate)`
- primitives that the styled crate does not re-export kept out of its
  semver promise, or the re-exports removed

Exit criteria:

- every remaining public item has a docs page or doc comment that says what
  it is for
- `cargo-semver-checks` runs against the audited surface in the release gate

## Stage 13a: 0.6.4 and 0.6.5 Blocks (complete)

Goal: more whole screens, and only the components they need
([RFC 0082](rfcs/0082-blocks-and-block-driven-components.md)). Needs no
Dioxus release; if Stage 14 opens first, the task in progress finishes and
the rest ships as 0.7.x.

Deliverables:

- 0.6.4: the `signup`, `pricing`, `landing`, `inbox`, and `chat` blocks,
  built from the existing components
- 0.6.5: the Tree component and the `files`, `schedule`, and `checkout`
  blocks, then a measured decision on lifting form errors and a file drop
  area out of the blocks

Exit criteria:

- every block passes the block registry tests, compiles in the generated
  fixture, and has a docs page, a site page, and a site interaction check
- Tree passes its keyboard browser check, template parity, and `verify:csp`
- each lift decision is recorded with its line counts

Follow-up, 0.6.6: Context Menu opens from Shift+F10 at the focused element,
which the `files` block's keyboard delete needed, and the `schedule` block
gains the month Calendar that the copied calendar helpers made possible.

## Stage 14: 0.7.0 Dioxus 0.8

Historical target. See the [current plan](#after-0120).

Goal: move to Dioxus 0.8 before 1.0, so 1.x does not start on a Dioxus line
that is about to be replaced.

Starts when `cargo search dioxus --limit 1 --color never | grep -qE '^dioxus = "0\.8\.[0-9]+"'`
exits 0.

Measured on 2026-10-07 at `v0.6.0` against `0.8.0-alpha.1`: the crates,
templates, blocks, site, and demos build and test without a source change,
and the browser interactions pass once `dx` 0.8's default hot-patching is
turned off. Before the release, the browser checks learn both `dx` lines, the
fullstack hydration check becomes a script in the release gate, and
`npm run verify:dioxus-next` reruns this measurement on each 0.8
pre-release (M215 in the [TODO Plan](../TODOs.md)).

Exit criteria:

- release gate, browser checks, Desktop and Mobile self-tests, and a
  fullstack hydration check pass on Dioxus 0.8

## Stage 15: 1.0

Historical prerequisites. Revisit the version baseline before planning an RC.

Goal: freeze the API after outside use.

Deliverables:

- `1.0.0-rc` releases that change only bugs and docs
- a call for feedback in the Dioxus community, with the issues it raises
  triaged

Exit criteria:

- Stages 11 to 14 are complete
- at least one app outside this repository has built on an `rc` and its
  issues are closed or deferred with a reason
- no breaking change was needed during the `rc` period

Measured on 2026-10-07 at `086e7de`: `verify:semver` treats `1.0.0-rc.1` to
`rc.2` as a major change and lets it break the API, no crate declares a Rust
floor, and there is no issue form for outside feedback. These are fixed before
Stage 14 ends; the `rc` releases start after `v0.7.0` (M217 to M219 in the
[TODO Plan](../TODOs.md)).

## Not Planned Before 1.0

Use the [historical criteria](../TODOs.md#deferred-re-evaluate-when)
with the current issue tracker. For example, check requests for swipe
gestures with `gh issue list -R dioxuspress/dioxus-ui --state all --search "swipe"`.

- form state and validation, chart tooltips, swipe gestures, a DOM portal and
  right-to-left Slider, Resizable, and Calendar keys
- generating templates from the crate, while `CRATE_ONLY` in the parity test
  stays at 10 entries or fewer
- new components or blocks without an issue that asks for them, beyond
  RFC 0082's blocks and the components they need
