# Command

Command provides command palette and searchable action list parts. Focus stays
in the input while arrow keys move the highlight, and Enter or a click chooses
an item. Filtering stays with the app.

## Source Copy

```bash
dxui add command
```

## Crate Feature

```toml
dioxus-shadcn = { version = "0.11", default-features = false, features = ["command"] }
```

## API Surface

- `Command`
- `CommandInput`
- `CommandList`
- `CommandEmpty`
- `CommandStatus`
- `CommandGroup`
- `CommandLabel`
- `CommandItem`
- `CommandSeparator`
- `CommandShortcut`
- `ActiveDescendantState` (crate only)
- `command_class`
- `command_input_class`
- `command_item_class`
- `command_matches`
- `command_fuzzy_matches`
- `command_fuzzy_score`

## Behavior

`Command` owns which option is highlighted and links the input to the list
([RFC 0077](../rfcs/0077-component-owned-state.md)). The query stays with the
app, which filters the items it renders, and `Command` reports the chosen
item through `on_select`:

```rust
let mut query = use_signal(String::new);
let items = [("calendar", "Calendar"), ("settings", "Settings")];

rsx! {
  Command {
    on_select: move |value: String| run(&value),
    CommandInput {
      value: query(),
      placeholder: "Type a command...",
      oninput: move |event: FormEvent| query.set(event.value()),
    }
    CommandList {
      for (value, label) in items.into_iter().filter(|(_, label)| command_matches(label, &query())) {
        CommandItem { key: "{value}", id: "command-{value}", value, "{label}" }
      }
    }
  }
}
```

- The first enabled option starts highlighted.
  The input's `aria-activedescendant` names it and the item has
  `data-highlighted`.
- ArrowDown and ArrowUp move to the next or previous enabled option and stop
  at the ends. Home and End highlight the first and last enabled option.
- Typing, including Space, goes to the input. When the query changes, the
  highlight goes back to the first enabled option of the re-rendered list.
- Enter or a click on an option calls `on_select` with its `value`, or its
  `id` without one. Focus stays in the input. Disabled items are skipped and
  cannot be chosen.
- Moving the pointer over an option highlights it.
- Click or tap the input to focus it and place the caret. The highlight
  scrolls within the list, including on initial render. When using a
  0.11.0 source copy, refresh `listbox.rs` to pick up both fixes.
- When nothing matches, keep `CommandList` mounted and render
  `CommandEmpty` beside it. This keeps plain text outside the listbox.
  The input then has no `aria-activedescendant` and Enter does nothing.
- `command_matches(label, query)` is true when the trimmed query is empty or
  the label contains it, ignoring case.
- The input has an id and `aria-controls` naming the list, both generated.
- `CommandInput` and `CommandList` must be inside `Command`; otherwise they
  render nothing and log which root they are missing.

To announce how many items match, render `CommandStatus` every time and
change only its text; an empty text says nothing:

```rust
let matches = items.iter().filter(|(_, label)| command_matches(label, &query())).count();

rsx! {
  CommandStatus {
    if query().is_empty() { "" }
    else if matches == 0 { "No results" }
    else if matches == 1 { "1 result" }
    else { "{matches} results" }
  }
}
```

`CommandStatus` renders a visually hidden `role="status"` region with
`aria-live="polite"` and `aria-atomic="true"`. `CommandEmpty` is usually
rendered only when nothing matches, so it is not announced on its own.

The Web renderer is covered by `npm run verify:runtime-interactions`.

## Accessibility Notes

In the upcoming release, `CommandInput` draws a 2 px keyboard focus
outline inside the field. It uses `--dxui-focus` when set and
`--foreground` otherwise. The dialog example includes the same
outline for 0.11.0. In forced colors a second outline marks the action
that Enter will run. If the whole palette already has a focus ring,
use `focus-visible:outline-transparent` on the input to keep just
the outer ring in ordinary colors. For a 0.11.0 source copy, update
`command.rs` and rebuild Tailwind.

When positioning the dialog near the top on 0.11.0, keep
`translate-y-0` on `DialogContent`. Otherwise the default centering
can move the input above the viewport.

Input uses combobox semantics, list uses listbox semantics, and items use option
semantics. `CommandStatus` announces the text the app gives it (see
[RFC 0027](../rfcs/0027-combobox-and-command-result-announcements.md)).
Wrap `CommandInput` in a `label` to name it. `CommandShortcut` displays
a hint. The app must register the binding and handle any conflicts
with browser shortcuts. For custom ranking use `command_fuzzy_score`
before rendering the options.
