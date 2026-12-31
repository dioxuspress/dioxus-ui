# Mockup

Mockup frames content as a browser window, an application window, a
terminal, or a phone, for product and documentation pages.

## Source Copy

```bash
dxui add mockup
```

## Crate Feature

```toml
dioxus-shadcn = { version = "0.12", default-features = false, features = ["mockup"] }
```

## API Surface

- `MockupBrowser`
- `MockupWindow`
- `MockupCode`
- `MockupCodeLine`
- `MockupPhone`
- `mockup_frame_class`
- `mockup_code_line_class`

```rust
rsx! {
  MockupBrowser { url: "https://example.com", content_class: "p-8", "Hello" }
  MockupCode {
    MockupCodeLine { prefix: "$", "cargo install dioxus-shadcn-cli" }
    MockupCodeLine { prefix: "$", "dxui add mockup" }
    MockupCodeLine { highlight: true, "Added mockup" }
  }
  MockupPhone { div { class: "grid h-full place-items-center", "App" } }
}
```

## Behavior

See [RFC 0072](../rfcs/0072-menu-and-mockup.md).

- `MockupBrowser` shows three window dots and, with a `url`, an address
  field; `MockupWindow` shows the dots only. Content goes in a bordered area
  below, styled with `content_class`.
- `MockupCode` stacks `MockupCodeLine`s in a terminal-styled block that
  scrolls sideways when lines are long. A line's `prefix` is shown before it
  and excluded from text selection; `highlight` marks the line.
- `MockupPhone` is a rounded frame with a camera notch around a display area
  with a phone screen's proportions, styled with `display_class`.

## Narrow frames

In the current source the address can move below the dots.
The phone shrinks with the container and the notch stays
within 60% of the screen width. Keep important text below
the notch. Use `content_class: "p-[min(5%,1.5rem)]"` to make
room for enlarged text in a window.

The terminal is a keyboard stop. Arrow keys scroll long commands
with the highlight behind the full line. Use `tabindex: "-1"`
when the content always fits. For 0.11.0 set `tabindex: "0"`
on `MockupCode` and `class: "min-w-full w-max"` on each line.
Refresh `mockup.rs` together with its `default_attribute` helper
and rebuild Tailwind for the frame defaults.

## Accessibility Notes

The dots, notch, and line prefixes are `aria-hidden`, so a screen reader
reads only the content. The address field is text, not a link. When a mockup
shows an image of an app rather than live content, give the image its own
alternative text.
