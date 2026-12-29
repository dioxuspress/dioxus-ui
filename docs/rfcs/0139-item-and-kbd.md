# RFC 0139: Item and Kbd reflow

- Baseline `42ba71a5f92fd7ea21bc84b308548ee229c705d7`, Dioxus 0.7.10 and published 0.11.0
- Work tracked in [M284](../../TODOs.md#m284-item-and-kbd)

## Component defaults

The [320 px check](../roadmap.md#m284-baseline) reproduces a zero-width
column in Item. Wrap slots when media, a 9 rem content column and actions
cannot share a line. Let the column shrink on its own line. Align actions
to the logical end and wrap multiple controls. Chat and Inbox depend on
the compact title and two-line message preview. Keep these defaults and
test explicit multiline overrides for contact information. Make selection
visible in forced colors and respect both motion settings.

At 200% root text and 0.12 em letter spacing, a single `PrintScreen`
key needs 217 px in Chrome 159 and 221 px in WebKit 26.5. Setting only
the maximum width leaves the grid too wide. Allow long labels to break
within the key and check all three sizes. Keep native `kbd` semantics,
the existing APIs, independent features and matching CLI templates.

## Examples

Use a contact list with initials, names and addresses aligned at the
start and a star button at the end. Keep each favorite across language
changes. Use the existing accent for selected rows and a filled star
to indicate state without relying on color. Keep addresses left to right.

The site binds Control+K and Meta+K to search. A copied app does not
have that listener. Pair real keyboard navigation actions with their
keys in a bilingual reference. Keep key sequences in reading order
and allow a whole combination to move below its description.

Check both languages, RTL, Touch, keyboard, text spacing, scoped CSS,
strict CSP, both local and published installs and optimized Pages.
Repeat the [width survey](../roadmap.md#recheck-at-double-text-size).
