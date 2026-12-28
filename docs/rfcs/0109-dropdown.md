# RFC 0109: Dropdown

- Baseline `de9c93ef`, Dioxus 0.7.10 and the 0.11.0 Web recipes
- Work tracked in [M254](../../TODOs.md#m254-dropdown)

## Reproduction

Center View in Touch at 320 × 380. In Chrome 159 and WebKit 26.5
the right edge is at 253 px with normal text, 344 px at 150% and
456 px at 200%. Limiting the panel to the viewport less 16 px
brings the last two edges to 312 px. The Share submenu fits with
the short example strings. Change the first item to
`longprojectname1234567890` at 200% and its width reaches 418 px.

With the same limit applied to View, set the direction to RTL.
The checked label in Chromium spans x = 164 to 287. Its mark
occupies 255 to 287. The shortcut touches the label and reads
`/+Ctrl`. In LTR the mark and shortcut both clear the label.

## Plan

1. Bound both levels in `dropdown_content_class`. Let long text
   wrap. Reserve space at inline start for marks and separate key
   hints at inline end. Preserve class overrides and mirror the
   changes in the CLI template. Check root and nested widths, Home,
   End, directional arrows, Escape and trigger focus in both engines.
   Keep the existing placement script while these browser checks pass.
2. Localize Actions and View in place. Use a local Atlas project
   with reversible changes to pinning, sharing and removal. Show the
   choices in View on a miniature editor. Scope Ctrl+/ to that example
   and preserve state on language changes. Use the existing surface,
   accent and foreground tokens, left-aligned labels and compact
   status text. Keep the `dropdown,button` dependency set.

Run the site check with `--webkit-search`, the interaction and
template checks, generated fixtures and both `verify:example-installs
--run` modes. Check the optimized site and compare the published
0.11.0 Web entries separately. No external sharing or storage.

## Component results

The width limit alone kept View inside the viewport, but the long
submenu still reached x = 320. Its auto width grew when the placement
script set `left`. Using `w-max` with the same limit measures the final
width before positioning. The long submenu starts at 8 and ends at
312. The existing `w-56` override still wins for View. Both levels
share the same class helper. No placement script changed.

With the direction set to RTL, the label now ends at x = 239 and
the check starts at 255. Inline padding and a separate writing
direction for the shortcut keep `Ctrl+/` legible. Refresh `dropdown.rs`
and rebuild Tailwind. Use inline-start padding and margin for custom
insets and shortcut spacing.

On the original examples with the fix applied, Chrome 159 and WebKit
26.5 each passed 72 panel checks across two directions, three text
sizes and four viewport widths from 240 to 640 px. End brought the
last entry into view. Escape returned focus to Share, then Actions.
