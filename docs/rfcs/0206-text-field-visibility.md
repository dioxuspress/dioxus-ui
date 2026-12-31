# RFC 0206: Text field visibility

- Baseline `5b85073a`, Dioxus 0.7.10
- Work in [M351](../../TODOs.md#m351-text-field-visibility)

## Evidence

At 320 × 568 with 200% text and Touch, center Message on
the Textarea page. Tab once. The next field spans y = 524 to
652. Tab again and reverse with Shift+Tab. The same field now
starts at y = 15 under an 81 px sticky header. Reversing on
Input also hides part of the compact field. The focus rings
from [RFC 0205](0205-text-field-focus.md) follow the controls.

## Decision for this version

At 320 and 768 px both Chrome 159 and WebKit 26.5 still clip
fields with a header-sized scroll margin and a 5 px bottom
margin. A 6 rem bottom margin also leaves failures.

Use the site's existing preview focus handler. On Input and
Textarea wait for native scrolling, then move only enough to
show the field and its 4 px forced outline. Check the active
element again before scrolling. If the editor is taller than
the available space, preserve the browser's caret position.
Keep the existing behavior on forms elsewhere. The header
belongs to the site, so leave the crate and CLI unchanged.

## Acceptance

Measure every forward and reverse Tab stop before any manual
scroll or pointer interaction. Include large text, both languages
and directions, forced colors and macOS WebKit. Verify that a
visible field stays put and a stale callback cannot scroll the
next field. Check the optimized Pages build under strict CSP.
