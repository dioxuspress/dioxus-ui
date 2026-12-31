# Code Tabs

Code Tabs provides an underlined tab bar and switching code panels for
side-by-side comparison of commands, languages, or code examples. The
`CodeTabs` root owns the selected tab, or follows `value` when the app
controls it.

## Source Copy

```bash
dxui add code-tabs
```

## Crate Feature

```toml
dioxus-shadcn = { version = "0.11", default-features = false, features = ["code-tabs"] }
```

## API Surface

- `CodeTabs`
- `CodeTabsList`
- `CodeTabsTrigger`
- `CodeTabsContent`
- `CodeTabsActivation`
- `code_tabs_class`
- `code_tabs_list_class`
- `code_tabs_trigger_class`
- `code_tabs_content_class`

## Behavior

Use a distinct `value` for each item. Localized values, spaces and
punctuation are supported. Generated IDs keep ASCII letters, digits, `-`
and `_`. Other bytes now use `~HH` escapes instead of hyphens. Read
`aria-controls` and use `getElementById` to find a panel.

`CodeTabs` owns which code tab is selected and links its triggers and panels
(see [RFC 0077](../rfcs/0077-component-owned-state.md)). Start it with
`default_value`, or control it with `value`; `on_value_change` hears every
change either way:

```rust
rsx! {
  CodeTabs { default_value: "typst",
    CodeTabsList { class: "flex-wrap", "aria-label": "Compare markup syntax",
      CodeTabsTrigger { value: "markdown", "Markdown" }
      CodeTabsTrigger { value: "latex", "LaTeX" }
      CodeTabsTrigger { value: "typst", "Typst" }
    }
    CodeTabsContent { value: "markdown", class: "[direction:ltr]",
      pre { code { "# Heading\n\nUse **bold** and `code`." } }
    }
    CodeTabsContent { value: "latex", class: "[direction:ltr]",
      pre { code { "\\section{{Heading}}\n\nUse \\textbf{{bold}} and \\texttt{{code}}." } }
    }
    CodeTabsContent { value: "typst", class: "[direction:ltr]",
      pre { code { "= Heading\n\nUse *bold* and `code`." } }
    }
  }
}
```

Double the braces in RSX strings to display literal LaTeX braces.
For example, `{{Heading}}` renders as `{Heading}`. The example sets
`flex-wrap` explicitly so it also wraps on published 0.11.0.
Set the direction on the scrolling panel so the ends of these
left-to-right lines stay reachable in a right-to-left layout.

- The triggers form one Tab stop on the selected trigger. Tab from it moves
  into the visible code panel, which has `tabindex="0"`.
- Left and Right move focus between enabled triggers and wrap; Home and End
  jump to the first and last. Moving focus selects the focused trigger
  (automatic activation).
- With `activation: CodeTabsActivation::Manual`, keys only move focus, and
  Enter, Space, or a click selects.
- The current source uses `border-foreground text-foreground` for
  the active tab and muted text for the others. The published 0.11.0
  styles use the primary color. On light or saturated presets, use
  `[&>[aria-selected=true]]:text-foreground [&>[aria-selected=true]]:border-foreground`
  on the list for readable selection.
- In the current source, buttons wrap onto another row and a long
  label breaks inside its button. Use `class: "flex-nowrap"` on
  `CodeTabsList` to keep a single scrollable row. Leave long lines
  in a `pre` so only the code panel scrolls horizontally.
- Keyboard focus uses an inset outline. In forced colors, the
  selected tab keeps a text underline when focus moves to the panel.
- `CodeTabs` links each trigger to its panel with `aria-controls` and
  `aria-labelledby`. A part outside a `CodeTabs` renders nothing, and Dioxus
  logs that it must be inside one.

The Web renderer is covered by `npm run verify:runtime-interactions`.

## Accessibility Notes

The list uses `role="tablist"` with `aria-orientation="horizontal"`, triggers
use `role="tab"` with `aria-selected`, and panels use `role="tabpanel"`.
`CodeTabsList` passes through attributes, so name the tab list with
`aria-label` or `aria-labelledby` (see
[RFC 0040](../rfcs/0040-composite-widget-names.md)).
