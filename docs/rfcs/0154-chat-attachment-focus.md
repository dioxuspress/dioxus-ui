# RFC 0154: Chat attachment focus

- Baseline: `38749374`, Dioxus 0.7.10
- Work: [M299](../../TODOs.md#m299-chat-attachment-focus)

## Evidence

Open `/blocks/chat?lang=en` on optimized Pages at 320 by 560 px.
Drop `a.md`, `b.md` and `c.md` on Message composer. Press Enter on
Remove for `b.md`, `c.md` and `a.md` in turn. Chrome 159 and WebKit
26.5 leave focus on `body` each time. With three picked files named
`same.md` of 1, 2 and 3 bytes, removing the second reuses its
button for the third. The remaining sizes and sent text are
correct, but every button has the same accessible name. The
transcript keys these siblings by filename alone.

Replace the middle filename with 72 copies of `x` and `.md`.
At double text, Tab from the first action through the next two.
Both engines put the last button's center behind a site selector.
At 768 by 560 px and normal text WebKit hits the scrolling
container at the center of the middle action. Checking only
`activeElement` or the width of the form misses both failures.

## Decisions for this version

1. Give each queued file a stable identity and keep the mounted
   Remove button with that file. Focus the next button after
   removal, the previous button at the end, or Message when
   empty. Distinguish same-name files using their position and
   size. Keep the draft and IME behavior. Send only survivors in
   order and release the queue on send or conversation change.
   Sent files have a fixed order and can use their position.
2. Keep the focused control reachable in the scrolling queue
   and on the site. Probe actual hit targets after Tab and
   removal before any test scroll. Check narrow and wide
   layouts with both short and long names.

The Chat block owns the queue and knows the empty target. The
[upload example](0153-attachment-preview-reflow.md) returns to
Restore instead. Keep `ChatFile`, `ChatSend`, the nine component
dependencies and the shared Attachment API unchanged. Revisit
the primitive if the same hit check fails in a standalone
Attachment group with the block layout removed.

## Acceptance

Extend `checkChatComposer` for both Pages and a new local
`dxui add chat` install. Run `npm run verify:example-installs -- --copy chat`,
repeat with `--run`, and test an optimized build with
`npm run verify:site -- --navigation --webkit-search`. Check keyboard,
touch, double text, both writing directions and a fresh queue
after sending. No upload service or global focus selector is needed.

## Queue results

The new `checkChatComposer` failed on the old build at Remove
`c.md`. The button existed but was inactive. Pending files now
keep a local ID and mounted button until removal, send or a
conversation change. Focus follows the vacated position after
rendering. The draft stays in the original textarea.

The same check passed on optimized Pages in Chrome 159 and
WebKit 26.5. Both source copy commands above passed, including
native and Wasm compilation and `dxui doctor`. Chromium 149 and
WebKit 26.5 ran the copied app under strict CSP. The test checks
the identity of the surviving third button, its new size and
position label, and the 1 B and 3 B entries in the transcript.
It also checks Enter during IME composition, Shift+Enter, sending
files without text and removing a new file after switching chats.

Use the updated local CLI to generate this block. Existing copies
and the published 0.11.0 CLI retain their previous behavior.
Update `src/blocks/chat.rs` in an existing project, preserving
local edits. The callback still receives names and sizes alone.
