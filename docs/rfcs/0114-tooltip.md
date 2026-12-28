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
and the type specimen's code style. Center each demonstration
and let the controls wrap. Keep a visible manual copy path.

    [Copy link]   selectable address and live result
    [Top] [Right] [Bottom] [Left]   border preview
    [Bold B] [Italic I] [Underline U] [Code M]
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
