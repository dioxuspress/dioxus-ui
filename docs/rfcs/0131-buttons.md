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
