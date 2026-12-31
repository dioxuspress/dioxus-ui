# RFC 0114: Tooltip

- Baseline `5a064d0c`, Dioxus 0.7.10 and published Web recipes 0.11.0
- Work tracked in [M259](../../TODOs.md#m259-tooltip)

## Reproduction

At 320 × 380 and 200% text, focus Right and Left in Four sides.
Chrome 159 and WebKit 26.5 place both descriptions from x = 49
to 320 over the center of their buttons. Top and Bottom leave
the center visible. Even at normal size Right overlaps by 25 px.

Give a trigger a custom ID and an existing `aria-describedby`.
Both browsers lose the original description. The panel gets fixed
positioning without coordinates. Cancelling Escape still closes it.
Calling `focus()` and `blur()` in one turn leaves it open.

The three Chinese previews have English controls. Copy link is
38 px tall and increments a local count. The shortcut example
reports button clicks without applying the indicated commands.

## Plan

1. Keep horizontal placement when either side fits. If neither
   fits, use the larger vertical space. Check the reported side,
   resizing, a long unbroken word, custom IDs, descriptions,
   cancelled Escape, rapid focus changes and press dismissal.
   Keep other overlays' placement rules. Test SSR, both browser
   engines, strict CSP, hydration, template parity and overrides.
2. Localize all three examples and keep the user's selections
   across language changes. Verify real clipboard writes, denied
   access, keyboard activation, Touch, RTL, 200% text and both
   Web installation paths. Check the optimized site.

## Example design

Keep the site's existing sans face, primary ink, muted text,
border and focus ring. Reserve monospace for the URL, keycaps
and the type specimen's monospace style. Center each demonstration
and let the controls wrap. Keep a visible manual copy path.

    [Copy link]   selectable address and live result
    [Top] [Right] [Bottom] [Left]   border preview
    [Bold B] [Italic I] [Underline U] [Mono M]
                 live type specimen

Buttons toggle individual borders or text styles. Put keycaps
on the buttons so the hints survive a tap. Handle plain letters
only while a formatting button has focus. Ignore modifiers,
repeat and composition. This avoids competing with browser
commands and site search. Keep the first demo on `tooltip`
alone. Only the clipboard demo needs a Web binding. Revisit
these choices if `checkTooltipLanguage` or the isolated Web
installs show a missing action or dependency.

## Component results

`cargo test -p dioxus-shadcn --all-features tooltip` failed three
of six checks on the baseline. The server emitted duplicate IDs,
omitted the open description and lacked viewport limits. All six
pass with the ID list rendered by the trigger. The shared hover
script no longer searches for descriptions on every DOM change.
The CLI already included `default-attribute` via `overlay-root`.
`cargo check -p dioxus-shadcn --no-default-features --features tooltip`
also passes.

`checkTooltipPanel` failed the separation check on the previous
site build. Chrome and WebKit now keep the same four descriptions
between x = 8 and 312 at 200% text. The two side descriptions
both move above the trigger with a 4 px gap. Resize the open
example from 1366 × 820 to 320 × 380 at double text size and back.
Both horizontal placements return to their requested side.

The test also substitutes a 240-character word, checks the actual
side against the button bounds, and verifies Escape, cancellation,
composition and immediate blur. Recheck Hover Card after changes
to the shared focus handler. These are Web and SSR results.

## Example results

Before the change, the first click showed “Copied 1 times” while
the clipboard still read `pending`. `checkTooltipLanguage` failed on
the missing URL. The new demo writes the canonical Tooltip URL.
Chromium verified the actual clipboard, read-only fallback after
denial, unchanged clipboard on failure and successful retry.
At 320 × 380 and 200% text, Tab reached the read-only field and
Select All covered the entire address in both languages.
The binding is confined to this example and its Web manifest.

Button presses now change individual borders. The four letter
keys and clicks update a text sample. The scope of these shortcuts
is the formatting group. Switching languages preserves the current
style, borders and copy result. At 200% text a first draft of the
border preview needed 224 px inside a 206 px area. An explicit
single grid column lets the preview shrink. The site check now
compares scroll and client widths at that size.

Chrome 159 and WebKit 26.5 each passed 48 combinations of width,
language, direction and text size. Each run checked 162 open
tooltips and 64 simulated taps. Chromium passed 216 Touch layouts
across the three examples, two languages and 36 theme settings,
plus 30 axe scans across light, dark and Nord. This excludes
physical devices, native WebViews, screen readers and Firefox.

In separate server-rendered apps, compare `dxui init --crate`
with `dxui init --crate --scoped` using the Chinese examples.
Expose hidden panels, check computed styles with default and
raised surfaces, minify CSS and compress at gzip level nine.

| Example | Enabled features | Full CSS (bytes) | Scoped CSS (bytes) | Elements matched |
| --- | --- | ---: | ---: | ---: |
| Copy link | `tooltip` | 16,648 | 4,224 | 9 |
| Four sides | `tooltip,button` | 16,707 | 5,426 | 18 |
| Shortcuts | `tooltip,button,kbd` | 16,627 | 5,524 | 23 |

Across all 182 site examples, unchanged English bodies fell from
100 to 97 and unchanged control strings appeared in 76 previews,
down from 79. These counts include names and sample data.
The optimized site's CSS, JavaScript and WebAssembly together
grew from 1,618,155 to 1,626,140 bytes at gzip level nine,
including the follow-up below.

Run `npm run verify:example-installs -- --run tooltip_basic tooltip_sides tooltip_shortcut`
and repeat with `--copy`. Both checked English and Chinese clipboard
content, built three isolated Web apps and passed under strict CSP.
The same six Chinese recipes from the optimized site also passed
with the published 0.11.0 crate and CLI. Existing 0.11.0 apps need
the development component changes for the new placement and focus
behavior.

## Follow-up on anchored dismissal

The full navigation run also caught a timing issue on the File
actions menu. Click the button twice. Both engines ignore a second
press between `aria-expanded=true` and the first placement. A press
one frame later works. Only Context Menu uses point placement.
Register its outside press listener before waiting for a frame and
clean it up on early exit. Exercise both timings, including the
existing right-click and touch cases.

As a stress case, replace the Right tooltip with a 1,200-character
word at 320 × 380. Chrome allows Tab to focus the 162 px scroll area.
Escape then drops focus to the document body. WebKit tabs directly
to Bottom. An explicit negative tabindex skips the scroll area in
Chrome but fails the axe keyboard access check. Preserve native
scrolling. Return focus to the trigger on actual dismissal from
inside a tooltip, without reopening it or moving outside focus.

Also test a first tap on an unfocused trigger. The layout probes
above tapped buttons immediately after Escape, with focus still on
each button. On a fresh page in Chrome, tapping Copy link writes
the URL but also opens its tooltip. The event trace shows a touch
`pointerup` followed by compatibility `mousedown`, `focusin`,
`mouseup` and `click`. The focus event identifies the touch source.
WebKit moves focus to the containing panel and keeps the tip closed.
Ignore touch-generated focus while preserving the action and the
next keyboard focus. Recheck the same case without prior focus.

On Top, the same tap also lost its action. The tooltip entered
the flex row before placement and the browser delivered mouseup
and click to a div. The new check requires both a changed pressed
state and a closed tooltip. The Popover width check had a similar
timing problem. Measuring the full width with the panel in normal
flow gave a 45% result after halving. Wait for fixed positioning
and the 100% reading before measuring. Keep the 50% assertion.

### Results

`checkContextMenuReposition` and `checkTooltipPanel` both failed
on `a24a0645`. The first menu stayed open and Escape left Right
inactive. Both pass after moving the point menu listener ahead of
placement and sharing focus return with Hover Card. Four presses
in the first frame closed the menu four times per engine. Escape
from the scroll area restored Right in Chrome. In WebKit focus
remained on Bottom.

Repeat the 64 taps per browser, explicitly blurring each button
before tapping. Every tap changed the intended border or style
and left the tooltip closed. Both engines reported a successful
copy from a first tap, a mouse click and Enter. Only Chromium
ran clipboard readback and permission denial. The development
script checks the focus event's touch source. Existing 0.11.0
copies still have the old press timing.
