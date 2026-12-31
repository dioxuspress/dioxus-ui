# Message Scroller

Message Scroller provides controlled transcript viewport parts and pure scroll
intent helpers for chat, logs, and message feeds.

## Source Copy

```bash
dxui add message-scroller
```

## Crate Feature

```toml
dioxus-shadcn = { version = "0.12", default-features = false, features = ["message-scroller"] }
```

## API Surface

- `MessageScroller`
- `MessageScrollerViewport`
- `MessageScrollerContent`
- `MessageScrollerBottomAnchor`
- `MessageScrollerUnreadMarker`
- `MessageScrollerJumpButton`
- `MessageScrollerMetrics`
- `MessageScrollerEvent`
- `MessageScrollerIntent`
- pure scroll intent helpers
- class helpers for every part

## Follow new messages

Try **Receive a message** twice. While you read earlier messages,
the transcript stays put and the unread count grows. Choose **Jump to
latest** to focus the transcript and see the newest message. Receive
another message and the transcript follows without taking focus.
Scroll up to pause. Scrolling to the end also clears the count.

Pass `dioxus::html::onmounted` and `dioxus::html::onscroll` through
the viewport's `attributes` prop in Dioxus 0.7. The example keeps
the mounted viewport and reads `scroll_top()`,
`client_height()` and `scroll_height()` in `onscroll`. It switches
to `Follow` within one CSS pixel of the bottom. It uses `onresize`
on the list and viewport to follow after new rows have taken up
space or the window has changed size. The jump
uses `MountedData::scroll` on the viewport itself. The unread
marker uses `class: "static"` in a separate row so it leaves room
for the button at large text sizes.

## Accessibility Notes

Message Scroller does not add feed, log, list, or live-region semantics by
default. `MessageScrollerViewport` is a Tab stop (`tabindex="0"`) with a
visible focus indicator so keyboard users can scroll it, and passes through attributes such
as `aria-label`; pass `tabindex: "-1"` when its content already has a
focusable element. Unread markers should contain visible text.
`MessageScrollerJumpButton` is a `type="button"` that takes `onclick`, where
the app scrolls and clears its unread state, and passes through other
attributes; icon-only jump controls need an `aria-label` from the app. Appends must not move focus automatically.

## Runtime Notes

The app supplies the measurements and scroll commands. Check the
intent helpers and exercise the example in both install modes with

```bash
node scripts/runtime-web-verify.mjs
npm run verify:example-installs -- --run message_scroller_chat
npm run verify:example-installs -- --copy --run message_scroller_chat
```

Desktop and Mobile scroll behavior remains deferred. Desktop WebView scroll,
resize, device scale, and focus preservation need a repeatable smoke path before
support is claimed. Mobile visual viewport, safe area, keyboard viewport,
native scroll, and reduced-motion behavior remain documentation-only until a
device or emulator command exists.

## Ownership Boundaries

Message Scroller owns static viewport composition, visible unread/jump states,
data attributes, Tailwind class maps, and pure intent math. Apps own scroll
metrics, scroll commands, async streams, virtualization, message IDs, history
loading, reduced-motion policy, and runtime adapters.
