# RFC 0210: Tag removal focus

- Baseline `b486680f`, Dioxus 0.7.10
- Work in [M355](../../TODOs.md#m355-tag-removal-focus)

## Evidence

Type `draft` in the Topics example. Move back to the last remove
button with Shift+Tab (Shift+Option+Tab in macOS WebKit). Activate
it with Enter or Space. Chrome 159 and WebKit 26.5 both keep the
draft but drop focus to the page in both languages. The next Tab
goes to different controls. Backspace in the empty editor already
keeps focus there.

## Decision for this version

Return keyboard users to the text input so they can keep typing
after removing any tag, including the only one. Keep the native
button click as the single removal path. Track the requested tag
by its existing key. Wait for the controlled list to lose that key.
Cancel the request if focus leaves the button or the user switches
to a pointer. Respect a parent that declines the request or focuses
another control. Leave touch and mouse focus to the browser.

Use the mounted input in the crate and the CLI template. Keep the
existing features, dependencies, form behavior and forwarded input
attributes. The 0.11.0 snippet can supply the styles from
[RFC 0209](0209-file-and-tag-input-focus.md). Restoring focus
depends on the component observing a controlled update.

## Acceptance

Check first, middle, last and only tags, successive removals and a
partially typed draft. Assert focus and the group ring before the
next keystroke. Cover a rejected change, focus moving elsewhere,
composition, pointer activation and disabled controls. Run the two
standalone installs and the bilingual preview under strict CSP.
Compare the optimized site size and check 0.11.0 separately.

## Browser results

On the baseline the editor focus assertion failed in Chromium and
WebKit after the native click removed a tag. The controlled fixture
also lost focus on its first accepted removal. The implementation
records the tag only when an activation key leads to a click. A
Dioxus effect checks the removal after rendering. This keeps the
existing draft and avoids cloning the list to track focus.

The preview exposed a second failure. Registering two `onmounted`
listeners caused Dioxus 0.7.10 to call the application handler twice.
Sharing one mount event brought the count back to one in Chrome 159
and WebKit 26.5. The preview checks the count and uses the forwarded
element to move focus to a different editor.

On optimized Pages, start with `a,b,c,d,draft` or `a,b,c,d,草稿`.
Tab back to a, c, d and b in that order. Alternate Enter and Space.
After every removal check the focused element, its indicator and
draft. After the last one type `!` and commit without refocusing.
Then remove the new tag by pointer. All 640 keyboard removals
returned focus. None of 80 taps or 80 mouse clicks forced focus
back. All 800 controls passed their nine hit points.

These 160 layouts cover both languages at 320, 375, 530, 768 and
1366 px, LTR and RTL, normal and double text in Touch. Chrome 159
and WebKit 26.5 ran in normal colors. Chromium 149 ran in light and
dark forced colors. Composition and empty Backspace still passed.

In a separate strict CSP app, hold back the requested deletion of B
from A, B, C. Drop C first and check B still has focus. Accept the
request later or replace B with D. Focus returns to the editor.
Moving to A or an outside input, disabling the field, clicking after
a rejected request and leaving before Space keyup all prevented
focus recovery. Disabled buttons emitted no changes. Both engines
passed these cases.

## Delivery and size

Run `npm run verify:example-installs -- --run tags_input_topics`
and repeat with `--copy`. Both development installs passed the
clipboard and Web checks under strict CSP, plus native checks
without `--run`. The existing 0.11.0 apps in both languages and
both install modes still lost focus on Space and Enter in Chromium
149 and WebKit 26.5, all 16 removals. Update the component in
source copies. The example alone cannot fix the published crate.

For a one-off comparison, adapt `scripts/delivery-verify.mjs` to a
native input and to a controlled TagsInput with two tags. Use the
same id and placeholder. For source copies change only `tags_input.rs`
from `b486680f` to the new template. Use release LTO, one codegen unit,
`opt-level = "z"`, wasm-bindgen 0.2.129, wasm-opt 134 `-Oz` and
bundled minified JS. Two links per case matched at gzip level 9.
The numbers cover the whole Web app and exclude CSS.

| Rendered input | Delivery | JS and Wasm bytes |
| --- | --- | ---: |
| Native | No UI dependency | 152,019 |
| Native | Unused `tags-input` feature | 152,019 |
| TagsInput | Previous source copy | 216,582 |
| TagsInput | Updated source copy | 222,782 |
| TagsInput | Crate with only `tags-input` | 223,814 |
| Label and native input | Crate with `label` | 183,502 |
| Label and native input | Also enable `tags-input` | 183,646 |
| Label and TagsInput | Both features rendered | 225,023 |

The copy grew by 6,200 bytes when rendered. Enabling `tags-input`
added zero when the app used no styled components and 144 bytes
when it already rendered Label. In the latter pair the optimized
Wasm only contained `TagsInput` and `tags_input.rs` once the
component was rendered.

The bilingual site, including
documentation and source previews, grew from 1,848,007 to 1,854,077
bytes. Its CSS stayed at 49,364 and JS at 25,515 bytes. Scoped
FileInput and TagsInput CSS stayed at 4,732 bytes. No new features,
scripts or dependencies are required.

## Verification

Formatting, workspace Clippy with warnings denied, 811 workspace
tests, registry, template parity, `npm run verify`, scoped CSS and
`./scripts/generated-fixture-smoke.sh` passed. The standalone
`tags-input` feature passed native tests and a Wasm check. The 62
runtime fixtures passed with and without strict CSP. Hydration and
motion checks passed. Optimized Pages passed the static 404 and
117 routes in both languages at 320 and 375 px.

dx 0.7.12 reported a mismatch with Dioxus 0.7.10 during successful
builds. Stable rustfmt skipped the nightly `format_strings` option.
Cargo reported a future compatibility warning for `block` 0.1.6.
Touch, composition and forced colors were simulated. Physical devices,
system IMEs, native WebViews and screen readers remain untested.
