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

## Site and published recipes

Actions changes the sample project locally. Removing Atlas leaves
Restore enabled. Restoring it retains pinning and visibility. View
renders the panel, status bar and minimap and announces their state
in a separate live region. A Ctrl+/ handler on the example ignores
repeat keys, extra modifiers and composition. A press on Actions
leaves the status bar alone.

The first copied View example used `w-56`. With the published 0.11.0
crate and CLI at 320 × 380, Touch and 200% text, it reached x = 456
and y = 507. Constraining the width and enabling vertical scrolling
put those edges at 312 and 372. Keep these bounds on the example
while the installer targets 0.11.0. That release still leaves the last
item outside the scroll area after End. Use the development version
for automatic focus scrolling and RTL check marks.

Both published Web modes measured 304 × 364 px after the change.
The last item ends at y = 498 before manual scrolling. The same
clipboard entries with the local crate and CLI kept the focused item
in view under strict CSP. Run
`npm run verify:example-installs -- --run dropdown_actions dropdown_options`
and repeat with `--copy`.

### Delivery measurements

Both examples enable only `dropdown,button` with default features
off. Compare `dxui init --crate` against `dxui init --crate --scoped`
in isolated projects. Computed styles matched for the Chinese Touch
SSR markup with panels revealed on default and raised surfaces.
The table reports minified CSS bytes with gzip level nine.

| Example | Broad | Scoped |
| --- | ---: | ---: |
| Actions | 16,596 | 6,140 |
| View | 16,659 | 6,415 |

With the two new examples the optimized site grew from 1,586,194
to 1,591,844 compressed bytes (+0.36%). Chrome and WebKit each
passed 84 layouts, 198 Touch hit probes and 210 simulated taps.
Chromium passed 144 Touch layouts across 36 theme settings and 24
axe checks in light, dark and Nord. Both examples left the control
text survey, which now flags 83 of 182 previews including sample data.
The checks cover desktop browsers with touch simulation. Physical
devices, native WebViews, screen readers and Firefox remain untested.

## Follow-up on c3a7371f

After opening Actions at 390 × 700, hover Share, then press the
forward arrow. In both Chrome and WebKit the submenu is visible
but focus stays on Share. Its first option has no tabindex. Opening
by keyboard alone works. Shift+Tab from the first item in either
root menu returns to the trigger in Chrome and leaves the menu
open. Forward Tab closes it. WebKit also closes it on reverse Tab
when it skips buttons.

Prepare hover-opened menu items for programmatic focus without
moving focus on hover. Send a focus dismissal when tabbing from a
menu to its anchor. Keep the existing dismissal setting, pointer
toggle and native Tab destination. Verify the keyboard handoff,
both tab directions and focus restoration in both engines and
mirror the scripts in the CLI.

The click check exposed another path in WebKit. When pressing the
open menu button, mousedown focuses the surrounding tab panel.
The menu closes on focus loss and opens again on click. A simulated
tap follows the same sequence. Keep focus in the open menu on button
mousedown until the click toggles it. Retain native pointerdown so
WebKit can still generate the click.

### Results

Hover now prepares focusable items before the first frame and leaves
focus on Share until the user enters the submenu. A return to the
anchor while tabbing goes through the existing focus dismissal rule.
In a separate app with `focus_outside: false`, both browsers kept the
menu open on reverse Tab. Clicking outside or pressing Escape closed
it. Pressing the open button by mouse, simulated tap or keyboard
closed the menu once. Chrome and WebKit each passed three successive
hover and arrow sequences in both directions for Dropdown and Menubar.

The full Pages check at `c3a7371f` covered 117 routes, 182 examples
and 33 presets on six pages. The follow-up adds 101 compressed bytes
to the site for a total of 1,591,945. The optimized follow-up passed
the static Pages check, navigation with WebKit search and both
languages at 320 and 375 px. Repeat `npm run verify:site` with
`--navigation --webkit-search` against a prepared artifact to check
the handoff. Refresh `listbox.rs` and `anchored_overlay.rs` for the
interaction fixes in source copies.
