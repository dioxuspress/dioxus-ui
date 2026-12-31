# RFC 0139: Item and Kbd reflow

- Baseline `42ba71a5f92fd7ea21bc84b308548ee229c705d7`, Dioxus 0.7.10 and published 0.11.0
- Work tracked in [M284](../../TODOs.md#m284-item-and-kbd)

## Component defaults

The [320 px check](../roadmap.md#m284-baseline) reproduces a zero-width
column in Item. Wrap slots when media, a 9 rem content column and actions
cannot share a line. Let the column shrink on its own line. Align actions
to the logical end and wrap multiple controls. Chat and Inbox depend on
the compact title and two-line message preview. Keep these defaults and
test explicit multiline overrides for contact information. Make selection
visible in forced colors and respect both motion settings.

At 200% root text and 0.12 em letter spacing, a single `PrintScreen`
key needs 217 px in Chrome 159 and 221 px in WebKit 26.5. Setting only
the maximum width leaves the grid too wide. Allow long labels to break
within the key and check all three sizes. Keep native `kbd` semantics,
the existing APIs, independent features and matching CLI templates.

## Examples

Use a contact list with initials, names and addresses aligned at the
start and a star button at the end. Keep each favorite across language
changes. Use the existing accent for selected rows and a filled star
to indicate state without relying on color. Keep addresses left to right.

The site binds Control+K and Meta+K to search. A copied app does not
have that listener. Pair real keyboard navigation actions with their
keys in a bilingual reference. Keep key sequences in reading order
and allow a whole combination to move below its description.

Check both languages, RTL, Touch, keyboard, text spacing, scoped CSS,
strict CSP, both local and published installs and optimized Pages.
Repeat the [width survey](../roadmap.md#recheck-at-double-text-size).

## Component checks

Run `cargo test -p dioxus-shadcn --all-features --lib -- item::tests kbd::tests`.
The original classes failed the two new cases and passed three controls.
All five pass with the new defaults. At 320 px and double text, the
original People example now gives content 158 px in Chrome and WebKit.
Cloning the selected badge wraps the actions inside the same 158 px
in both directions. The title still truncates at this point. The
contact example needs its explicit multiline override.

Both motion opt-outs removed the transition. Chrome forced colors
outlined only the selected row. Replace all three size samples with
`PrintScreen`, set line height to 1.5 and letter spacing to 0.12 em.
After wrapping the size row, all three keys fit 206 px in both engines
with computed font sizes of 22, 24 and 28 px.

## Selective delivery

Build a release Web app with default features off. Render `Kbd` with
Enter or a selected `Item` with all five slots, initials GH, Grace Hopper,
grace@example.com and Open. Use opt-level z, LTO, one codegen unit,
wasm-bindgen 0.2.129, wasm-opt 134 `-Oz` and esbuild 0.25.9. Sum the
gzip level 9 bytes of Wasm and bundled JS. Each pair of fresh links
matched. These numbers exclude CSS and the site.

| Rendered | Only required features | Both features enabled |
| --- | ---: | ---: |
| Kbd | 183,043 | 183,024 |
| Item | 184,853 | 184,860 |
| Both | 185,455 | 185,455 |

All five JS bundles were 9,493 bytes. With both features on, rendering
the key added 595 bytes and rendering the row added 2,431 bytes.

## Site results

Run [the browser and installation checks](../quality-gates.md#ci-plan).
The old site had no favorite buttons and neither preview had a language
attribute. At 320 px the updated People example leaves 150 px for text
alongside the avatar and button. Below 16 rem of available space the
content moves below them. At double text it has 174 px. Change one
favorite with Enter, switch languages and use Space to undo it.
Tapping each star twice restored the original state in both directions.
In Chat and Inbox at 1366 px, replace a sender and message with long
strings. Titles stayed on one line and messages on two at both sizes.

Doubling the root text and increasing letter spacing by 0.12 em split
Shift and Tab with a 0.25 rem gap. A 0.125 rem gap kept the group
together at 206 px. Control+K and Meta+K still opened site search.
The first version of the selected initials measured 4.36:1 on
Valentine. Using the primary token pair passed all 33 themes. Both
languages on both pages passed the contrast and axe checks.

Chrome 159 and WebKit 26.5 each passed 2,208 layouts. Check 23 widths
from 320 to 1440 px, both directions, both languages and root text
from 100% to 200% in 25% steps. Repeat 200% with increased letter
and word spacing. Use three densities for Item and one for Kbd.
The [survey](../roadmap.md#recheck-at-double-text-size) changed only
these two pages. Pages CSS, Wasm and JS grew from 1,703,100 to
1,707,471 bytes at gzip level 9.

## Example CSS

Use the copied Web example in a clean app. Compile the same Tailwind
input with the default scan, `dxui init --crate --scoped` and source
copy. Compare computed styles and geometry at 206 and 700 px, in
LTR and RTL, with and without forced colors. The 37 contact elements
and 18 keyboard elements matched. Removing the component file from
each scoped scan changed the result. Sizes below are gzip level 9 bytes.

| Example | Features | Default scan | Scoped | Copy |
| --- | --- | ---: | ---: | ---: |
| Contacts | item, button | 19,144 | 5,571 | 5,510 |
| Keyboard reference | kbd | 19,039 | 3,712 | 3,484 |

The scoped scan includes shared `density.rs`. Removing it from a
temporary Kbd input saved 201 bytes. The crate also exports its
helpers to apps. Removing that file from all scoped scans would
[break Touch targets](0125-tabs.md). Keep the shared scan in 0.11.
Single-feature Cargo checks passed with the [known unused primitives
warning](0117-tree.md#tree-build-cost).

## Installation checks

Four local apps passed `npm run verify:example-installs` with `--run`
in crate and copy modes. Repeat both modes with the published 0.11.0
CLI and the English and Chinese clipboard entries. The eight Web
apps passed under strict CSP in Chromium and WebKit. For the crate
apps, verify the registry version in Cargo.lock. The copy apps have
no dependency on the styled crate. The explicit classes in the
examples support the older defaults. The component fixes require
updated sources. Physical touch devices, native WebViews, Firefox
and screen readers were outside this run.
