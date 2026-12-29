# Chat

A chat screen: a conversation list, the open conversation's messages with
bubbles and attachments, and a composer that takes typed text and files
picked or dropped on it.

```bash
dxui add chat
```

Components: Attachment, Avatar, Bubble, Button, File Input, Item, Message,
Message Scroller, Textarea.

## Behavior

- `ChatBlock` takes `on_send`, called with a `ChatSend` (`conversation`,
  `text`, and `files`, each a `ChatFile` with `name` and `size`) for every
  message sent.
- Enter sends a message. While composing text with an IME, Enter
  confirms a candidate and keeps the draft and pending files.
  Shift+Enter inserts a line break that stays visible after sending.
  Send accepts text, files or both.
- In narrow conversations the controls and attachment contents
  wrap. Pending files scroll horizontally. Long names can scroll
  vertically within the same area to keep the transcript visible.
- Files come from Attach, a native file picker, or from a drop anywhere on
  the composer, a `FileDropzone` that marks itself while files are dragged
  over it. Remove individual files without clearing the draft.
  Send includes the remaining files in order, even when names repeat.
- The transcript is a reversed column, so the newest message stays in view
  as messages arrive, with no scroll script.
- The block reads only each file's name and size. For uploads, retain
  the file handles in your app when picking or dropping files.
  `on_send` receives metadata. Replace `sample_conversations` with your data.

## Accessibility Notes

The conversation list is a navigation named "Conversations" whose open
conversation has `aria-current`; it is hidden on narrow screens, where the
open conversation fills the screen. The transcript is a `log` named
"Messages", so screen readers announce new messages without moving focus.
The composer is a form named "Message composer"; its text area is named
"Message", the hidden file input is labeled by Attach and shows a focus ring
on the label, pending files are a group named "Files to send", and each
remove button names its file. With multiple files the button also
reports size and position. Removing a file focuses the next Remove
button or, at the end, the previous one. Removing the last file
returns focus to Message.
