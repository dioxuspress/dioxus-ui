# RFC 0092: A Visual Catalog for Dioxus Components

- Status: Implemented on the development branch in M236
- Created: 2026-12-27
- Baseline: `c2cc77b6`, Dioxus 0.7.10, published CLI 0.11.0
- Work: [M236](../../TODOs.md#m236-site-showcase)

## Evidence and scope

The deployed Chinese home page at 1366 × 860 repeats the catalog in
a 224 px rail beside 864 px of content. The first viewport shows one
working settings example and two dense lists of names. At 375 px the
rail already lives in a sheet. Keep the sheet and reserve the desktop
rail for the guides, blocks and reference pages. Keep the library defaults,
generated registry, release commands and example sources intact.

On Dialog, changing the installation mode on any example already changes
all of them. Each example repeats the same choice above a second row of
controls and three nested outlines. Move the shared choice next to the
page title and keep density local. Preserve the setup for each example.

## Layout

```text
Brand    Docs    Components    Blocks    Themes    Search    Preferences

dioxus-shadcn                             Live notification settings
What you can copy or enable                Theme swatches
Get started    Browse components
Example source and setup                  Task links

Components                               Category    Grid or list
Actions
[Button]   [Button Group]   [Command]   [Fab]   [Kbd]
```

Use system sans with a tight display face for the package name and
regular text at reading sizes. Reserve monospace for code. The repeated
folds of the mark and the settings backdrop tie the site to the layered
controls in the preview. Use ink `#18181b`, paper `#ffffff`, cobalt
`#2659e8`, sky `#67c4ff` and violet `#6b49dd` as the light reference.
Keep illustration colors separate from text, honor preset tokens and
avoid external fonts, animated decoration and new runtime dependencies.
Stack the example below the actions on a phone. A static hero illustration
alone would hide the library's strongest proof, an editable Rust example.

The gallery uses small SVG diagrams inside existing route links. Draw the
distinguishing parts of each control, borrowing the active palette. A
thumbnail is decorative and has a single focus target. Mounting all the
demos would add timers, dialogs, focus scopes and nested controls to links.
Require a drawing for every slug and a compact list for name-based scanning.
Keep the existing bilingual search shortcut and `#catalog` jump.

## Verification

Use `npm run verify:site -- --navigation` for focused failures and the
[Pages checks](../quality-gates.md#ci-plan) for the optimized build.
Check a theme change while a draft is open, the shared install mode,
per-example density, route coverage, keyboard focus, touch and 320 px
through desktop. Review actual screenshots in both languages and light
and dark schemes. Check both clipboard paths with the
[consumer test](../quality-gates.md#isolated-site-examples).
A future theme editor, native device testing and changes to the library
finish are separate decisions. The review here measures the website.

## Local results

At 1366 px the main column now measures 1120 px on Home. The first
static heading at 1280 px moved from x = 352 to x = 80, matching the
mounted page. Five preset shortcuts share the header theme selection.
The catalog test compares the grid and list links with the registry,
checks SVG bounds and uniqueness, then opens Dialog after filtering.

Dialog now has one installation group across its three examples.
Selecting Touch for the form leaves the terms example at its default
density. An early draft pushed the English trigger below a 320 × 568
viewport. The final trigger ends at y = 526. The reference links now
precede the examples. Each preview keeps a single outline, and expanding
Dependencies reveals the commands and manifest for that example.

The table compares the saved M235 and M236 local Pages builds. Count
only the active assets referenced from `index.html`, each compressed
separately with gzip level 9. Exclude duplicate preload references and
old hashes in the incremental build directory.

| Site asset | M235 bytes | M236 bytes | Change |
| --- | ---: | ---: | ---: |
| WASM | 1,384,699 | 1,397,471 | +12,772 |
| JavaScript | 23,458 | 23,459 | +1 |
| CSS | 38,290 | 39,296 | +1,006 |
| Total | 1,446,447 | 1,460,226 | +13,779 |

The 0.95% increase covers the whole site change. Consumer crates and
CLI templates are unchanged. The diagrams are authored separately from
the examples. Review their appearance when a control changes shape.
