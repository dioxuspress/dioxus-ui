# RFC 0104: Bilingual Toggle Examples

- Baseline: `7e75128a`, Dioxus 0.7.10 and the 0.11.0 Web recipes
- Work: [M249](../../TODOs.md#m249-bilingual-toggle)

## Findings

At 320 px, select Touch in both previews on `/components/toggle?lang=zh`.
The labels stay in English. Small and Medium are announced as “Compact
preview” and “Standard preview”. The three sizes toggle independently,
but the pressed color alone is hard to distinguish from hover.

On `/components/toggle-group?lang=zh` the formatting row takes 268 px
in 262 px. At 150% root font size the alignment and formatting rows
take 375 and 389 px in 234 px. Chrome and WebKit agree. Space on Left
already clears alignment. The single row is useful for toolbars.
Keep the current library default and opt into wrapping at the two
call sites. Revisit the group if the wrapped keyboard or hit tests
fail in `npm run verify:site -- --navigation`.

## Design

1. Use the visible button text for accessible names. Show bold and
   italic on a short sample and keep Underline disabled. List the
   selected sizes below the row, including a localized empty state.
   Keep all five independent pressed states on language changes.
2. Wrap both groups within the available width. Keep the group as the
   owner of selection, with stable values for both languages. Render
   the current alignment and applied styles on sample text. Preserve
   disabled Justify, multiple selection and clearing the last item.
   Left and Right arrows still follow document order across lines.

## Acceptance

At 320 px check labels, disabled items, 44 px Touch targets, Enter,
Space, one tab stop per group, arrow navigation, Home and End. Check
that moving focus leaves the selection intact and switching language
preserves both empty and changed states. Check wrapping at 150% and
200% root font size. Repeat in Chromium and WebKit, review themes,
contrast and compressed size. Run each copied Web entry under strict
CSP with only its own Cargo feature and with CLI sources. Check local
and published 0.11.0 installs.

## Short labels

The new Chinese Small label exposes a second problem. A 44 by 44 px
Touch toggle has a 6 px corner radius in the default theme. At offsets
of 21 px from its center three of the nine `hitGrid` probes miss it.
Replacing the label with B in either a toggle or a group item gives
the same result in Chrome and WebKit. A minimum width of 48 px passed
in this theme. A centered 44 px pseudo-element also passed at the
original width.

Give the sizes demo enough width under Touch on 0.11.0. Then check
both components with short labels in `npm run verify:controls`. Use
the existing Touch hit area for both to preserve layout. Test the
default and outline variants and switch back to Comfortable. Keep
caller overrides, the public class helpers and other densities intact.

## Wrapping

The first pass left Code alone on the second line at 320 px. At
10 px horizontal padding per side all four formatting buttons fit
at normal text size. At 150% the row wraps after Italic. At 9 px
padding Chinese labels lost corner hits in 0.11.0. Keep `px-2.5`
on this example and test ArrowRight from Italic at 150%.

## Results

`npm run verify:controls` first found three misses on **each** of the
44 px default button, outline button and group item. The 64 px item
passed. Using the existing density hit area kept all four widths.
The crate and generated copy passed the nine simulated taps per
button, group activation and return to Comfortable under strict CSP.
Only Touch uses the centered `::after`. Apps that style it directly
should move their decorations to a child. The feature list, public
class helpers and default group layout did not change.

For a separate size check, use the SSR fixture in
`scripts/scoped-css-verify.mjs` with default features off and a single
feature per run. Render a Touch outline toggle labeled B or a group
item labeled x. Compare `df1998d7` with this fix using
`dxui init --crate --scoped`. Chrome 159 and WebKit 26.5 went from
three misses to zero in both cases. Both engines delivered all nine
taps on each fixed control. The Playwright Chromium 149 shell exited
on a tap in this isolated test, so the Chrome run used the installed
browser. The two scoped scans selected their respective module
and shared helpers. Each produced identical CSS before and after
the fix. The unminified sizes were 19,274 bytes for Toggle and
19,080 for Toggle Group. With minification and gzip level 9 each
measured 3,998 bytes. The broad scan measured 16,387 bytes.

The optimized site passed 288 layouts in each engine at 320, 375 and
640 px across both languages, three densities and four font sizes
from 100% to 200%. Each engine also delivered 648 simulated taps to
the expected controls in the four Touch previews.

The four previews passed 288 Touch layouts across 36 theme options
and two languages. The light and dark accessibility and contrast tests
passed 36 times across initial, changed and cleared states. The
[control survey](../roadmap.md#bilingual-overlay-examples) went from
98 to 94 matches. Only these four previews left the list. The survey
also counts identifiers and sample data.

The [published version check](0095-bilingual-overlay-examples.md#published-version-check)
passed all eight Web apps with 0.11.0 under strict CSP. The published
packages still use the earlier hit area. The examples provide their
own spacing. No extra Cargo feature or Web dependency is required.

With the English and Chinese references included, the optimized site
went from 1,561,452 to 1,566,537 bytes at gzip level 9 (+5,085 bytes,
0.33%). The new total includes 1,503,029 bytes of WASM, 39,980 of CSS
and 23,528 of JS. Physical devices and native WebViews were not tested.
