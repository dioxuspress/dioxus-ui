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
