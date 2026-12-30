# RFC 0157: File selection and drop feedback

- Baseline: `c6c59e7e`, Dioxus 0.7.10 and published 0.11.0
- Work: [M302](../../TODOs.md#m302-file-selection-and-drop-feedback)

## Evidence

Open `/components/file-input?lang=en` at 320 by 560 px in Chrome
159 and WebKit 26.5. Pick `a.txt` in Documents. The preview fits.
Pick a file named with 72 x characters followed by `.txt`. Both
engines need 559 px in a 262 px column. At 200% text, Touch still
reaches all nine points of each input, but the browser's file
button runs out of room in the 181 px drop area.

The second picker has no `accept` and adds both copies of
`sample.txt`. Drop `x.PDF`, `x.txt` and a 10,000,001 byte PNG.
Both engines add all three despite the instructions. Disabled drops
add nothing. Switching languages leaves both examples in English.
Both loops also use the file name as the key even when names repeat.

## Decisions for this version

1. Keep Documents a small native picker with a PDF, Markdown and
   text filter. Label the control and associate its hint. Mirror
   the current selection in a wrapping list. Preserve duplicates
   in order and discard the previous list on replacement or clear.
   Browser chrome follows the browser locale. Localize the example
   and its copied entry point.
2. In the dropzone, send both paths through one handler. Append
   accepted names. Show the rejected names and reasons for the
   last batch, replacing stale errors on the next batch. Start
   empty. Match the final extension case insensitively and allow
   up to 10 MB (10,000,000 bytes) per file. Give keyboard and
   touch users a visible picker and keep disabled state in sync.
   Switching languages must preserve the selection and feedback.

The examples use names and sizes only. They do not transfer files
or verify their contents. An application that accepts uploads must
validate the actual files on the server. The two demos have different
rules and list lifetimes. Keep that policy in the demos. Revisit
the primitives if either delivered picker misses a Touch target,
loses its selection on a language change or forwards a disabled drop.

## Acceptance

Run `npm run verify:site -- --navigation` and
`npm run verify:example-installs -- --run file_input_upload file_input_dropzone`.
Repeat with `--copy`. Cover both languages, narrow and wide columns,
both directions, normal and double text, the size boundary, mixed
batches, repeated names, replacement and disabled input. Check the
clipboard recipes against 0.11.0 under strict CSP.

## Documents

On the old artifact `checkDocumentPicker` passed the short name
and failed the long name in both directions, even in a wide
viewport. The picker now has a single flexible track. Below
18 rem its native button gets the full width and the selection
appears below it. The list uses positional keys because every
change replaces the selection. Isolate the direction of each
name with `bdi`. Switching to Chinese with `文档.md` selected
kept both the list item and `input.files[0]` in both browsers.

At 320, 375, 480, 640, 767, 768, 1024 and 1366 px, check both
languages and directions, all densities and 100%, 150% and 200%
text. Chrome and WebKit each passed 288 layouts and 864 Touch
hit points. Each recorded 96 trusted clicks from simulated taps.
The test cancels those clicks before the OS dialog opens.

In 206 and 700 px columns compare the computed styles, including
`::file-selector-button`, in both directions with forced colors on
and off. Full, scoped and copy CSS matched at 19,421, 4,351 and
4,286 bytes respectively at gzip level 9. Omitting `file_input.rs`
from the scoped scan removed the border. The recipe needs only
File Input and Label.

## Dropzone

The previous example accepted `x.txt` and `big.png` at 10,000,001
bytes through a drop. It also showed two sample files before any
interaction. The first mixed batch in `checkDropzone` failed on that
build. The new list starts empty. One handler checks the picker
and drop events against the same filter and size limit.

| Name | Bytes | Expected on both paths |
| --- | ---: | --- |
| 72 x characters followed by `.PDF` | 10,000,000 | Keep |
| `extra.png` | 10,000,001 | Over 10 MB |
| `x.pdf.txt` | 1 | Unsupported format |
| `a.JsOn` | 0 | Keep |

Send this batch twice, once through each path. The list now has
four files. Disable the area and drop a valid file. Neither list
changes. Re-enable, press Enter and choose `ok.png`. The count is
five and errors clear. Choose `notes.md`, disable and switch to
Chinese. The accepted list, rejection and disabled state persist.
Both engines also passed drops on the nested input, empty drops,
Unicode names and a repeated name in a single batch.

On a 320 px screen at double text, the Chinese title initially
left the last character on its own line. The shorter title fits
on one line. A wrapping label covers the native picker's action,
so a name from a rejected batch cannot appear as the selection.
Focus shows a 2 px outline on the label. Enter and Space opened
the chooser in Chrome and WebKit. Tab and Shift+Tab kept both
controls visible, using Alt+Tab in WebKit on macOS. Neither
toggle key submitted the enclosing form.

Repeat the [Documents](#documents) layout matrix. Each engine
passed 288 layouts, 2,592 hit points and 288 simulated taps.
Chromium passed contrast and axe checks for all 33 presets with
duplicate names and a rejection in each language. The full,
scoped and copy CSS scans matched at 19,438, 6,222 and 6,128
bytes. The scoped scan without `file_input.rs` lost the dropzone
border. Only Badge, Button and Label accompany File Input.

## Delivery

Both examples passed local native checks and the two install
modes under strict CSP. Run each English and Chinese clipboard
recipe against published 0.11.0 with the crate and source copy.
All eight apps passed in Chromium 149 and WebKit 26.5. Both
Rust snippets in the [guide](../components/file-input.md) also
compiled against the published crate for native and Wasm.

The optimized build passed `npm run verify:site-pages` and
`npm run verify:site -- --navigation --webkit-search`. All
117 routes fit at 320 and 375 px in both languages. At gzip
level 9 the combined JS, CSS and Wasm grew from 1,772,346
to 1,776,558 bytes. CSS grew from 45,469 to 45,558 bytes.
The crate, CLI templates and dependencies are unchanged.
Native WebViews and actual screen readers remain untested.
