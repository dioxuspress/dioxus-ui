# Tags Input

Tags Input collects a list of short values, such as topics or email
recipients, shown as removable chips.

## Source Copy

```bash
dxui add tags-input
```

## Crate Feature

```toml
dioxus-shadcn = { version = "0.11", default-features = false, features = ["tags-input"] }
```

## API Surface

- `TagsInput`
- `tags_input_class`

```rust
let mut topics = use_signal(Vec::<String>::new);

rsx! {
  TagsInput {
    "aria-label": "Topics",
    placeholder: "Add a topic",
    tags: topics(),
    on_tags_change: move |tags| topics.set(tags),
  }
}
```

Enter or an ASCII comma adds the trimmed draft unless it is empty or already
present. Pasting `rust, web, wai` adds the first two topics and leaves
`wai` in the input. Backspace in an
empty input removes the last tag, and each chip has a remove button. Changes
call `on_tags_change` with the new list. `remove_label` prefixes the remove
buttons' names, "Remove" by default. Other attributes go to the text input.

## Accessibility Notes

The tags are a `ul`, so assistive technology hears how many there are, and
each remove button is named "Remove {tag}". Name the text input with a
`Label` or `aria-label`. Enter adds a tag instead of submitting a form (see
[RFC 0060](../rfcs/0060-input-components.md)).

During composition, use Enter to accept a candidate. Press Enter again
to add the tag. In Touch each remove button has a separate 48 px target.
Long tags wrap and the input can move to its own line.

The ring around the group uses `--dxui-focus` or the theme
foreground. Invalid groups keep a destructive ring. Tab to a
remove button to see its own focus indicator. The Topics example
includes these focus styles for 0.11.0.

In the development version, press Enter or Space on a remove button
to return to the input with your draft intact. Focus moves only when
the parent removes that tag and leaves focus on the button. A click
or tap keeps the browser's normal focus behavior.

In 0.11.0, focus can fall back to the page after keyboard removal,
a composing Enter can commit the draft and adjacent Touch targets can overlap.
Update `tags_input.rs` in existing source copies and rebuild Tailwind.
See [RFC 0132](../rfcs/0132-tags-input.md) and
[RFC 0210](../rfcs/0210-tag-removal-focus.md) for the checks.
