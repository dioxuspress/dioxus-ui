# File Input

File Input is a styled native file picker for uploads and imports, with a
drop area for files dragged onto the page.

## Source Copy

```bash
dxui add file-input
```

## Crate Feature

```toml
dioxus-shadcn = { version = "0.11", default-features = false, features = ["file-input"] }
```

## API Surface

- `FileInput`
- `FileDropzone`
- `file_input_class`
- `file_dropzone_class`

```rust
rsx! {
  Label { r#for: "avatar", "Avatar" }
  FileInput {
    id: "avatar",
    accept: "image/*",
    onchange: move |event: FormEvent| {
      for file in event.files() {
        println!("chose {}", file.name());
      }
    },
  }
}
```

Leave `value` unset. Read the current selection with `event.files()`
in `onchange`. Two files can have the same name. When replacing
the entire selection, render the names in order with an index key.
`accept`, `multiple`, and other attributes go to the input. `invalid` sets
the destructive border and `aria-invalid`. Upload transport stays app-owned,
as with Attachment.

## Drop Area

`FileDropzone` passes the dropped files to `on_files`. The picker
and the drop area can share a handler because both give you a
`Vec<dioxus::html::FileData>`.

```rust
let show_files = |files: Vec<dioxus::html::FileData>| {
  for file in files {
    println!("{} ({} bytes)", file.name(), file.size());
  }
};

rsx! {
  FileDropzone {
    role: "group",
    "aria-label": "Attachments",
    on_files: show_files,
    "Drop files here"
    FileInput {
      class: "mt-3",
      multiple: true,
      "aria-label": "Choose attachments",
      onchange: move |event: FormEvent| show_files(event.files()),
    }
  }
}
```

- It sets `data-dragging="true"` while files are over it. The base
  classes show a primary border and background. It counts entries
  and exits, so moving across its children does not clear the state.
- A drop with no files, or onto a `disabled` area, calls nothing.
- `class` merges over the dashed border, padding, and centered text.

`accept` guides the picker. It cannot enforce what gets dropped.
The [dropzone example](../../site/src/examples/file_input_dropzone.rs)
passes both events to one handler. It checks the final extension
and a 10 MB limit per file (10,000,000 bytes), keeps valid files
in order and explains each skipped file in the latest batch. This
is a local preview. Validate file contents and size on the server
when implementing uploads.

## Accessibility Notes

The native file input supplies the button, the chosen file names, and the
keyboard behavior. Name it with a `Label` (see
[RFC 0060](../rfcs/0060-input-components.md)).

Dropping needs a pointer, so put a `FileInput` or another picker inside or
beside a `FileDropzone`. Name the area with `aria-label` and, when it
stands alone, `role: "region"`.

In the development version, keyboard focus uses `--dxui-focus` or
the theme foreground. Invalid fields keep a destructive ring. In
forced colors, `FileInput` shows a system outline. The Documents
example includes the focus styles for 0.11.0. Leave 4 px around
the picker for the outline. If the picker is transparent, put a visible
`focus-within` outline on its label as in the drop area example.
