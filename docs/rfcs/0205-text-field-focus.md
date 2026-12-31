# RFC 0205: Text field focus

- Baseline `31bbaa42`, Dioxus 0.7.10
- Work in [M350](../../TODOs.md#m350-text-field-focus)

## Evidence

On the optimized site, open Input and Textarea at 375 × 660.
In Chromium 149, use the keyboard to focus the email and message
fields. In each language 11 of 33 presets fall below 3:1 against
the surrounding background. Pastel gives 1.37:1 for Default,
Soft and Ghost and 5.17:1 for the invalid email. Setting
`--dxui-focus: var(--foreground)` on the two normal fields
raises the minimum across presets to 5.45:1.

## Decision for this version

Use the foreground as the fallback for the two primitives and
their independent CLI templates. Keep explicit `--dxui-focus`,
raised surfaces, destructive rings and caller classes. Changing
the shared palette would also recolor unrelated uses of `--ring`.
Test the primitives without any example classes in scoped CSS.

The published 0.11.0 fields use `ring-ring` and `outline-none`.
Scope compatibility styles to the two copied examples and allow
room for the outline at the viewport edges. Remove those styles
when both published installation modes pass the same focus checks
without them.

## Acceptance

Measure the three variants and invalid states in both languages
across 33 presets. Require 3:1 or better. Check Tab, blur, disabled
fields, the 140 to 141 character boundary, both forced palettes,
large text and RTL. Verify crate and source installs under strict
CSP, including the published release. Record the optimized cost.

## Browser results

Both Rust tests and all four bilingual preview checks failed
on the old fallback. The new classes keep the 2 px ring and
accept either a focus token or a caller's ring utility. The
scoped test also exercises fields without a raised surface.

At 375 × 660, compare the middle of the left edge with a pixel
6 px outside it. Sample the two pixels immediately outside the
border. In Chromium 149 all 396 normal samples now reach 3:1.
The minimum is 5.45:1 in Valentine. Pastel reaches 18.10:1.
All 132 invalid samples match the old results, with a minimum
of 4.98:1 in Abyss. The invalid fixtures are the email and a
141-character message. Text contrast and axe checks passed.
Removing the example's compatibility classes gave identical
results across both languages and all 33 presets.

Chrome 159 passed 240 cases including forced light and dark.
WebKit 26.5 passed 80. The runs included 560 simulated taps in
Touch across five widths from 320 to 1366 px, LTR and RTL and
normal and double text. Deleting the 141st character restores
the normal ring. Tab removes the old shadow and skips disabled
fields. These hit checks center each field before sampling.
Without centering, double text can leave part of the next field
off screen. See the [M351 reproduction](../roadmap.md#next-candidate-for-m351).

## Installation and cost

The two example wrappers set `--ring` on the enclosed controls,
allow a system outline and reserve 4 px on each side at the
default font size. In published 0.11.0 apps, removing those
utilities placed the field at x = 0 and removed its outline in
forced colors. The development primitives work without those
utilities. No new features or dependencies are needed.

With gzip level 9, optimized Pages CSS increased from 49,284
to 49,336 bytes. With the bilingual reference updates, combined
JS, Wasm and CSS increased from 1,845,792 to 1,846,157 bytes.
The scoped fields fixture used 5,751 bytes of gzipped CSS
compared with 19,771 bytes for the broad scan.

## Verification

Run `npm run verify:example-installs -- --run input_states textarea_basic`
and repeat with `--copy`. Both development modes passed native
and Web checks. Each Rust feature passed independently. Formatting,
Clippy, 806 workspace tests, registry, template parity, generated
fixtures and `npm run verify` passed.

Copy the displayed source, manifest, entry and commands in both
languages. All eight published 0.11.0 apps passed in Chromium 149
and WebKit 26.5 under strict CSP. The optimized Pages PR check
covered 117 routes in both languages at 320 and 375 px. Hydration,
motion and 62 runtime fixtures also passed.

The build reported dx 0.7.12 with Dioxus 0.7.10 and a future
compatibility warning for `block` 0.1.6. Touch and forced colors
were emulated. No physical devices, native WebViews or screen
readers were tested.
