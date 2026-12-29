# RFC 0153: Attachment preview reflow and focus

- Baseline: `3969c4df`, Dioxus 0.7.10 and published 0.11.0
- Work: [M298](../../TODOs.md#m298-attachment-preview-reflow-and-focus)

## Evidence

On the optimized site open `/components/attachment?lang=en` at
320 by 560 px. Set the root font size to 200%. Measure the
inner elements before scrolling. Chrome 159 and WebKit 26.5
give the first two gallery titles 52 px for 186 and 185 px of
text. The first description shows 64 of 192 vertical pixels.
Even the image cards lose their filename extensions.

In Upload states, the filename and status columns shrink to
zero. The first Remove button starts at 210 px and is 118 px
wide. Its center misses the button even after focus. Press
Enter on the first, second or last action. Focus falls to
`body` in both engines. Restore disables itself without giving
focus to a restored file.

With a stacked layout, 4% padding, wrapping and no line limit,
the same 206 px column gave each name 188 px. All eight names
and descriptions fit, including the two wrapped image names.

## Decisions for this version

1. Keep the sizes and orientations in the gallery. Give each
   filename and description room to wrap. Choose the number
   of cards from available space and text size. Replace
   duplicated filenames in the media slots with visual previews.
2. Keep the file order independent of language. Remove a file
   and focus the following action, falling back to the previous
   one or Restore for an empty list. Restore the original order
   and focus the first restored file. Keep file-specific button
   names, visible progress and errors in English and Chinese.
   Use mounted buttons within each example instance.

The compact title, two-line description and scrolling strip
are useful defaults for message attachments. The example owns
the list and knows which controls survive removal. Use existing
class overrides and Dioxus events. Revisit the shared component
if either standalone installation fails these checks with the
same example source.

## Acceptance

Run `npm run verify:site -- --navigation` and
`npm run verify:example-installs -- --run attachment_gallery attachment_states`.
Repeat the latter with `--copy`. Check the rendered apps against
published 0.11.0. Inspect inner text bounds at normal and double
text in narrow and desktop layouts. Check keyboard and touch,
the state after switching languages, and focus after partial
and complete removal and restoration in both browsers.
