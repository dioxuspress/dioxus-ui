# RFC 0118: Skeleton

- Baseline `119aaaf7`, Dioxus 0.7.10, published Web installs 0.11.0
- Work tracked in [M263](../../TODOs.md#m263-skeleton)

## Reproduction

Open Skeleton at 320 px in Chrome 159 and WebKit 26.5. At normal
text size the page fits. Eight bars in the four table rows already
cross into their neighbors. At double root text size the preview
has 206 px available. The profile needs 416 px and loses its avatar,
the list takes 505 px and the table scrolls through 896 px. The
document itself is 562 px wide. In Chinese all three loading names
are still in English.

The examples supply fixed widths. In both engines the component
already hides decorative shapes and runs one two-second pulse per
shape. Reduced motion and an ancestor with `data-dxui-motion="off"`
each stop it. Keep the component, templates and animation API intact.
Recheck the component if `npm run verify:example-installs -- --run skeleton_list`
fails on the motion controls in the standalone app.

## Plan

1. Size the bars relative to the space left after the avatar and
   the gaps. Align the table header with four columns of data,
   including the trailing amounts. Keep the full composition at
   320 px. Measure each shape, including in RTL, at normal and
   double text size. Check the pulse with each opt-out separately.
2. Give the status text a language and keep it outside any busy
   region. Let the reader swap a profile between its placeholders
   and content with one persistent button. Keep the two lines and
   avatar aligned on both sides of the swap. Use local data so the
   example has no network or timer dependency. Check focus, language
   changes, both install modes, scoped styles and optimized Pages.

## Layout

Use the existing theme's accent for placeholders, muted foreground
for secondary text and border for row dividers. Keep the site's
typeface. Match the profile's name and occupation to its two text
lines. Vary the lengths in the activity feed to suggest entries of
different lengths. Keep the numeric column aligned to the end.

    ●  ▬▬▬▬▬          ●  Lin Yu
       ▬▬▬               Designer

    ▬▬▬  ▬▬▬▬  ▬▬    ▬
    ──────────────────
    ▬▬▬  ▬▬▬   ▰    ▬▬

The profile imports Button for its action. The feed and table
should still work with `dxui add skeleton` alone.
