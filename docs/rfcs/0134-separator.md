# RFC 0134: Separator visibility and narrow layouts

- Baseline `6169cfaa`, Dioxus 0.7.10 and published 0.11.0
- Work tracked in [M279](../../TODOs.md#m279-separator)

## Evidence and scope

The [baseline](../roadmap.md#m279-baseline) reproduces on
Chrome 159 and WebKit 26.5. At double text the row needs 332 px of
the available 206 px. Wrapping the row leaves a divider and Source
outside it. Three equal tracks break Source across lines. The Chinese
preview still has the English copy.

In Chromium forced colors all three backgrounds match the canvas.
An outline draws two lines. Setting the fill to the system color
`CanvasText` gives a single visible pixel in either orientation
without disabling the browser's color adjustments. Use that variant
in the crate and source template. Keep the normal border token,
orientation sizes, API and caller overrides. Expose orientation on
semantic separators only. Test both orientations and decorative
markup through SSR and check the generated CSS in a browser.

## Example

Use a workshop listing with one structural break. The two vertical
rules decorate the schedule. Give them a height relative to the text
and divide spare space between items. Keep the time together and
align the title and description to the start. Use the site's sans
serif, foreground, muted foreground, border and background tokens.

```text
Dioxus workshop              Dioxus 工作坊
Build a toolbar in Rust.     用 Rust 做工具栏
────────────────────────     ────────────────
Fri   │   14:00   │  UTC     周五 │ 14:00 │ UTC
```

Check the layout and accessible tree after changing language and
direction at 320 px through 200% text. Keep the example compatible
with the published crate and CLI using only `separator`. Verify
both clipboard installs under strict CSP, compare scoped and copied
styles, run the optimized Pages checks and repeat the 102-page survey.

## Component checks

Run `cargo test -p dioxus-shadcn --no-default-features --features separator --lib separator::tests`.
Both new tests failed on the baseline. The untyped `bg-[CanvasText]`
and the `color:` hint for this literal both left conflicting overrides
in the output. The explicit background property lets the existing
class merge apply a different forced color while retaining `bg-border`.
All three tests passed. Keep the test override split in the Rust test
so the Tailwind scan skips its unused rule.

For the pixel check, use the base class and both sizes from each
of the crate and CLI template at `v0.11.0` and in development. Load
the generated site CSS. Place an 80 px square at (10, 10) on a
100 px canvas. Stack a horizontal and a vertical line in the square.
In Chrome 159 with forced colors, sample the center row and column
of a screenshot against the top left pixel. All samples matched the
canvas with the old classes. With the new classes the only difference
on each axis was at 10 px, black on white in light mode and white on
black in dark mode.

## First use and incremental cost

Adapt `scripts/delivery-verify.mjs` with a single horizontal line.
Use a native `div` with the same classes, role and ARIA attributes,
then render `Separator {}` instead. Sum the whole app's JavaScript
and Wasm sizes at gzip level 9, excluding CSS. Use the workspace
lockfile, Rust 1.101, LTO, one codegen unit, wasm-bindgen 0.2.129,
wasm-opt 134 `-Oz` and esbuild 0.25.9. Link each app twice.

| Rendered | Styled crate features | Bytes |
| --- | --- | ---: |
| Native line | No dependency | 152,074 |
| Native line | separator | 152,074 |
| Separator | separator | 182,930 |
| Separator | All 102 | 182,933 |
| Copied Separator | No dependency | 182,235 |

The first two builds had byte-identical JavaScript and Wasm files.
Only the latter three contained the component name and the vertical
size string. Each pair agreed. The 30,856 byte increase for the
first rendered component includes shared code. The CLI copied
117,860 bytes of Rust, including 1,779 for `separator.rs` and
104,355 for the shared class table.

Repeat the first and third cases with `Button { "Next" }` before
the line and the `button` feature enabled. Both runs measured
211,458 bytes with the native line and 212,367 with Separator.
Switching to Separator added 909 compressed Wasm bytes and left
the JavaScript size unchanged. A project using just a horizontal
thematic break can use a native `hr`. The smaller marginal cost
applies to this Button fixture.

## Site results

At 320 px with double text, the schedule, both vertical dividers
and the full-width horizontal rule fit 206 px. With 0.12 em of
extra letter spacing, the Chinese row wrapped at `text-sm`. Use
`text-xs` for the three pieces of metadata and `text-balance` for the
description. In the first Chromium build the last character in
工具栏 landed on a line of its own. In both browsers a text range
over 工具栏 or “in Rust.” now occupies one line.

Check the preview at 23 widths from 320 through 1440 px, five
root text sizes from 100% through 200%, two languages and both
directions. Chrome 159 and WebKit 26.5 each passed 460 layouts
with the dividers between their neighbors, a common center line
and no page overflow. In Chromium, both languages passed axe and
text contrast checks in all 33 presets and at double text in light
and dark. Forced colors were emulated. Physical devices, native
WebViews, Firefox and screen readers remain untested.

At 320 px and double text, add 0.12 em letter spacing, 0.16 em
word spacing and 1.5 line height. Both engines kept at least 3 px
on either side of each divider in English and Chinese, LTR and RTL.
The accessibility snapshots show two paragraphs, one separator and
the schedule text. In the 102-component survey, only Separator changed
document width, from 389 to 320 px in both languages.

The optimized CSS, JavaScript and Wasm total 1,688,621 bytes at
gzip level 9, up 933 from M278.

## Install checks

Run `npm run verify:example-installs -- --run separator_basic` and
repeat with `--copy`. Both modes passed the clipboard comparison in
English and Chinese and ran the Chinese entry under strict CSP.
Copying from the optimized site into four Web apps with the published
0.11.0 CLI and crate also passed in both languages and both modes.
Each app showed all three lines in Chromium forced colors. The example
supplies the system fill for older builds. Existing copies need that
class or a refreshed `separator.rs` and a Tailwind rebuild.

For the Chinese recipe, generate CSS with the local CLI using the
crate's full scan, `--crate --scoped` and `--copy`. At gzip level 9
these gave 18,820, 3,466 and 3,226 bytes respectively. Only the
`separator` component was requested. Both the scoped and copied
projects passed `dxui doctor`. Compare the ten rendered elements
at 206 px with double text and 700 px with normal text in Chromium.
Geometry and sampled styles matched in both directions with forced
colors on and off. Removing `separator.rs` from the scoped scan
collapsed the horizontal rule and both verticals to zero thickness.
