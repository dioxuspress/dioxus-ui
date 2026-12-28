# RFC 0131: Button hover and narrow groups

- Baseline `037843a2`, Dioxus 0.7.10 and published 0.11.0
- Work tracked in [M276](../../TODOs.md#m276-button-hover-and-narrow-groups)

## Evidence and scope

The [theme sweep](../roadmap.md#next-candidate-for-m276) found 32
hover failures across 280 combinations on the default surface.
The same labels passed on raised buttons. In a 206 px preview at
double text size, three attached buttons need up to 346 px. Their
labels and the history commands are already localized.

## Decisions for this version

1. Keep the Primary, Secondary and Destructive fills opaque and
   limit Soft to 12% on hover. Use the existing depth variable
   to draw a fine inner edge in the label color on flat buttons.
   Keep raised shadows, custom fills, class overrides and motion
   settings. Check a system outline when forced colors hide shadows.
   Keep the change in Button and its CLI template. Revisit global
   token changes if the raised control fails the same contrast test.
2. Use the example column's width to replace the three alignment
   labels with paragraph icons when space runs out. Keep their
   accessible names and the current value in text. Preserve the
   direction of physical alignment and the logical seams of the
   attached group. Keep the layout decision in the demo. Revisit
   the primitive if `npm run verify:site -- --navigation --webkit-search`
   still finds missed Touch targets or clipped focus after reflow.

## Appearance

Keep the site sans serif and theme palette. Use the existing
background, foreground, accent and muted foreground for the
paragraph, selection and lines. Center the controls. Use the same
uneven lines in the icons and sample so the selection can be read
without color. Keep the command history beside the sample when
space allows and below it otherwise.

```text
[ Left | Center | Right ] [ Undo          ]
[        Center aligned ] [ Redo          ]
[          ━━━━━━━      ] [ Clear history ]
```

## Checks

Reproduce both issues on the previous Pages build. Exercise hover,
press, keyboard, disabled and loading states, reduced motion, custom
classes, forced colors and the 35 color schemes. Check Rust, CLI
parity, generated assets, hydration and strict CSP. Test both
directions, languages, Touch and double text, including undo after
a resize. Compare crate and source installs locally and with 0.11.0.
Verify optimized Pages and repeat the [width survey](../roadmap.md#recheck-at-double-text-size).

## Button results

Run `cargo test -p dioxus-shadcn --no-default-features --features button --lib button::tests`.
Three tests failed and eight passed before the change. The new
override test still failed after changing the percentages. The
class merger recognizes `color-mix(…)` directly, but only recognizes
the `color:` hint on a variable. Removing the redundant hint lets
`hover:bg-accent` replace the default. All eleven tests now pass.
An explicit `shadow-none` still removes the depth utility.

The new navigation check first failed at 3.75 in Abyss. For the
full sweep, open Button with reduced motion, move the mouse to
each variant and confirm it matches `:hover` after changing themes.
Finish any remaining color transitions before sampling with
`lowContrastText`. Repeat with `data-dxui-surface="raised"` on
the preview. Chrome 159 and WebKit 26.5 each passed all 560 cases.
The primary shadow changed on hover and again during press on both
surfaces. A 50% fill override applied. Disabled and busy buttons
ignored pointer input. In Chromium forced colors the primary button
had a solid outline on hover.

Apply the [0.11.0 classes](../components/button.md#api-surface) to
the Chinese Touch example. Build with published crate and source
installs and the preset styles under strict CSP. On both paths
Primary, Secondary and Destructive in Abyss gave alpha 255 out of
255 with underlines. Soft in Valentine gave 31 out of 255. Check
the entire preview after transitions settle. Sampling another
button mid-transition gave a spurious failure during the first run.

## Button delivery

Run `npm run verify:delivery` with Rust 1.101.0, wasm-bindgen
0.2.129, wasm-opt 134 and esbuild 0.25.9. Repeat each release
link. The two gzip level 9 totals for Wasm and JavaScript agree.

| Render | Bytes |
| --- | ---: |
| Native button | 151,999 |
| Native button with Button enabled but unused | 151,999 |
| Button alone | 211,258 |
| Button with all 102 features enabled | 211,312 |
| Button from source | 210,709 |

Enabling unused features had little effect on this app's output.
The first Button still costs 59,259 bytes over a native button.
The CLI writes 125,879 bytes of Rust including 104,355 bytes for
the shared class table. Scanning the whole crate gives 17,419
gzip bytes of minified CSS. Scanning Button and density gives
4,574 and scanning the source copy gives 4,515.

## Group focus evidence

At `037843a2` Tab from Left to Center at 320 px and normal size.
Use Option+Tab in macOS WebKit. Both engines show the right edge
of the 2 px focus ring behind Right. In Chromium forced colors,
`box-shadow` and `outline-style` both compute to `none`. This occurs
even when the group fits. Raise the focused item above its siblings
and keep a system outline. Apply this to the primitive and template
so horizontal and vertical groups share the fix. Keep alignment
icons, selection styling and history specific to the example.
