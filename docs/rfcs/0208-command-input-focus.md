# RFC 0208: Command input focus

- Baseline `a320318a`, Dioxus 0.7.10
- Work in [M353](../../TODOs.md#m353-command-input-focus)

## Evidence

At 375 × 660, open the site search and Command dialog with Enter.
In Chromium 149 both English and Chinese previews fall below 3:1
in 11 of 33 presets. Pastel measures 1.37:1. Using the theme
foreground for the inset outline raises the minimum to 5.45:1.

## Decision for this version

Change the fallback in `command_input_class` and its independent
CLI template. Keep `--dxui-focus` first, the 2 px inset, caller
overrides and the forced color highlight. The inline palette uses
its own outer ring and a transparent input outline. The shared
ring token also affects unrelated components, so leave it alone.

The 0.11.0 input suppresses the default outline. Give the copyable
dialog example explicit focus utilities. Remove them when both
published installation modes pass the same checks without them.
Site search can rely on the library default.

## Acceptance

At mid-height compare each of the first two pixels inside the
left edge with the field background 6 px inside. Require at least
3:1 for each pixel across both languages and all 33 presets.
Check the bare component under scoped CSS, theme and caller
overrides, forced colors, large text, RTL, and touch targets.

Verify composition, filtering, selection, clipboard refusal,
dismissal and focus return. Test both install paths under strict
CSP, repeat with the published 0.11.0 examples, and compare the
optimized site and single-feature stylesheet sizes.

## Header layout found during verification

The published 0.11.0 dialog centers itself with a negative
translation. At 320 × 640 the example's explicit top offset
puts the input at y = −82.5 px in Chromium and WebKit. With
double text it moves to −216.5 px. Resetting only the vertical
translation puts it at 65 px in both cases. Keep this adjustment
in the copyable dialog so a focused input is visible on 0.11.0.

In Pastel, the existing rounded panel also clips the upper
outside corner of Close. Even with the button radius limited
to 4 px, Chrome missed one point on a centered 44 px target
in each of ten normal-text layouts per dialog. Leave a small
gap on the inline end and cap the button radius in both headers.
This kept the panel shape and passed all 80 trial layouts across
Chrome and WebKit. Test before increasing the font size, since
double text enlarges the control enough to hide this failure.

## Browser results

The Rust assertion and all four bilingual outline checks failed
on the baseline. In Chromium 149 the 132 final measurements on
the two dialogs all reached 3:1. Pastel went from 1.37:1 to
18.10:1 and the lowest reading was 5.45:1 in Valentine. Contrast
improved in 28 presets. Abyss, Caramellatte, Dim, Luxury and Silk
had lower readings, with a minimum of 7.88:1 in this group.

Chrome 159 passed 240 layouts including light and dark forced
colors. WebKit 26.5 passed 80. Each covered both languages, both
directions, normal and double text and widths of 320, 375, 530,
768 and 1366 px. All nine points on each input and Close button
hit the intended target. The two browsers also passed 320
simulated taps in ordinary colors. Arrow navigation updated
the active option while the input kept focus. Composition keys
left the dialog open and the current option unchanged.

## Installation and cost

In a separate SSR app, render `Command { CommandInput {} CommandList {} }`
with only `command` enabled. Use `dxui init --crate --scoped`,
minify the stylesheet with Lightning CSS and gzip at level 9.
The stylesheet went from 3,573 to 3,571 bytes. The bare input
went from 11 failing themes to zero. The shared scoped fixture
also checked the default and custom colors against the browser's
computed outline. No new dependencies or features were added.

The optimized Pages stylesheet went from 49,336 to 49,329 bytes
gzipped. Including the bilingual documentation and example,
the combined JavaScript, Wasm and CSS went from 1,847,303 to
1,847,931 bytes.

## Published 0.11.0

Copy the displayed snippet, manifest, Web entry and installation
commands for each language. Use the published CLI for local
modules and verify the registry source for the crate. All four
apps passed ordinary selection, filtering, Escape, focus return
and the header checks in Chromium 149 and WebKit 26.5 under
strict CSP. In Chromium, denying clipboard writes preserved the
previous clipboard entry and exposed the selected command for
manual copying.

The published version still handles keys during composition.
Open a fresh dialog for each key and dispatch a keydown event
with `isComposing: true`. In all eight browser and app combinations,
Arrow Down moved the highlight, Enter attempted to copy the first
command and Escape closed the dialog. The example's layout changes
do not alter this behavior.

The development versions of `listbox.rs`, `dialog.rs` and
`modal_focus.rs` already guard these paths. Keep those guards in
the components so the example needs no extra event listeners.
The standalone test now checks the active option, focus and
clipboard during composition, then runs a real selection.

## Verification

Run `cargo test -p dioxus-shadcn --no-default-features --features command --lib`
and check the same feature on `wasm32-unknown-unknown`. All 15
library tests passed. Run `npm run verify:example-installs -- --run command_dialog command_palette`
and repeat with `--copy` to exercise both development paths
under strict CSP.

Formatting, Clippy, 809 workspace tests, registry, template
parity, `npm run verify`, `npm run verify:scoped-css` and
`./scripts/generated-fixture-smoke.sh` passed. The optimized
Pages build passed the static 404 and all 117 routes, with
English and Chinese layout checks at 320 and 375 px. The PR
site checks included WebKit search. Hydration, motion and all
62 runtime fixtures with and without strict CSP passed.

The build reported dx 0.7.12 with Dioxus 0.7.10 and the existing
future compatibility warning for `block` 0.1.6. Stable rustfmt
skipped the nightly-only `format_strings` option. Forced colors,
touch and composition events were simulated. No physical devices,
native WebViews, screen readers or real input methods were tested.
