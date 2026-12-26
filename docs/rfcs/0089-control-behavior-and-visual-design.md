# RFC 0089: Control Behavior, Density and Visual Design

- Status: Proposed
- Created: 2026-12-26
- Baseline: `v0.10.1`
- Work: [M228](../../TODOs.md#m228-interaction-correctness) and [M232](../../TODOs.md#m232-visual-design)

## Start with a screen

Use a notification settings card as the reference composition. A status
Badge, two Switch rows, secondary Reset and primary Save lead to a Dialog
with a summary, Cancel and Confirm. Toggle a row, cancel a save, then confirm
it. Changes remain local. Compare the same content, width and state under
today's theme and the proposed finish. Check a dense toolbar and an invalid
field beside it. This exercises visual hierarchy and actual behavior together.

The goal drawn from [daisyUI themes](https://daisyui.com/docs/themes/) is
a coherent relationship between shape, size, surfaces and states across
themes. The existing 33 palettes and semantic foreground pairs remain the
color source. Keep styling in the styled crate, templates and CSS. Keep
behavioral primitives independent of the visual treatment.

## Correctness before visual changes

| Observation | Proposed contract | Regression test |
| --- | --- | --- |
| [Group IDs](../../crates/dioxus-shadcn/src/roving_group.rs) turn each unsupported character into a hyphen. `账户` and `密码` produced the same SSR trigger ID. | Preserve safe ASCII values. Encode other UTF-8 bytes deterministically with a reserved escape outside the pass-through alphabet. Encode the escape itself. Keep group scope and part. | Tabs, CodeTabs and Accordion with both Chinese values, `a b`, `a-b`, punctuation and emoji. Verify every ARIA reference resolves exactly once through reorder and hydration. Duplicate logical values remain invalid. |
| Controlled [ColorPicker](../../crates/dioxus-shadcn/src/color_picker.rs) expands `#abc` on the parent echo while the user is typing `#abcdef`. | Hold the exact draft and caret during editing. An echo of the last preview leaves it intact. A distinct external reset replaces it. Normalize on a valid commit. Keep invalid drafts visible and mark them invalid. | Type one key at a time with a parent echo. Verify `#ABCDEF`, shorthand, paste, deletion, `allow_empty`, external reset, preset and native change. Enter followed by blur commits one edit once. |
| At a 390 px Touch preview the native color box measured 24 × 24 and the hex input 16 px high. A 44 px NumberInput step button exposed about 38 px vertically inside its clipped row. | Enforce the [RFC 0078](0078-touch-density.md) 44 × 44 CSS px target per action, including the wrapper's clipping and borders. Keep small visual marks. | Check center, corners inset by 1 px and edge midpoints with hit testing and actual activation. Include adjacent controls. A clipped 44 px child must fail. |
| The [Field example](../../site/src/examples/field_basic.rs) renders a hint and an error without linking them to inputs. | Give each description a scoped ID. Reference the error while it exists and keep the invalid state on the input. The app owns validation. | Check the computed accessible description before and after editing, with two instances on the page. |

## Visual proposal

Offer a scoped, opt-in finish first. A subtree attribute such as
`data-dxui-surface="raised"` selects the treatment independently of
`data-theme` and `.dark`. Apply tokens through complete utility strings
or low-specificity CSS in the component layer. Give each variable a fallback
to the existing value so a previous `dxui init` stylesheet keeps working.
Keep component rules next to their selected source where possible. A Button
app should pay for no Dialog rules under [scoped delivery](0088-selective-delivery.md).

| Proposed input | Initial trial | Review criterion |
| --- | --- | --- |
| `--dxui-radius-control` | 10–12 px for fields and actions | Input and Button align in a row. Icon corners stay inside the focus ring. |
| `--dxui-radius-surface` | 18–22 px for Card and Dialog | The outer curve surrounds the inner rows with consistent padding. |
| Border and shadow | 1 px semantic edge, shallow action shadow, elevated modal shadow | Light, dark and high-contrast presets distinguish the primary action and the modal boundary without relying on shadow alone. |
| Text and space | Title, supporting copy, tabular values, grouped row gaps | English and Chinese wrap without moving actions out of view. Long labels and 200% zoom work. |

Use the existing `BadgeVariant` and `BadgeStyle` separation when evaluating
Button. First map current variants internally to tone and appearance, for
example Primary to primary/solid, Destructive to destructive/solid, Outline
to neutral/outline and Soft to primary/soft. Keep `ButtonVariant`,
`button_class`, existing props, native submission and forwarded attributes.
Only propose independent public axes if real screens require missing pairs.
Adding fields even with defaults can break Rust struct literals.

## Density and state review

In the audit the visible examples had the same measured geometry at Compact
and Comfortable. A default Button measured 83 × 40 in both and 83 × 48 at
Touch. RFC 0078 originally left Compact close to the default. Treat a smaller
Compact as a design change. Pilot a 32 px medium control in an opt-in dense
toolbar beside the 40 px default. Preserve explicit Xs, Sm and Lg sizing,
the 28 px Xs Button, and the Touch floor. A medium size supplied explicitly
and a default medium are indistinguishable today. Document that mapping.

Review rest, hover on capable pointers, pressed, keyboard focus, loading,
disabled, invalid, checked and open where relevant. The loading action stays
disabled and named. The focus ring stays visible when shadows are removed.
Use [RFC 0090](0090-motion-and-lifecycle.md) for movement. Compare before
and after in light, dark, Acid and a low-saturation preset, then check settled
contrast on all presets. Include RTL, small screens and class overrides such
as `rounded-none`, `shadow-none` and `px-2`. Capture screenshots and rendered
dimensions. Require [the override contract](0076-user-class-overrides.md)
and template parity to pass. Remove the opt-in attribute to restore the
previous finish. Default changes need a separate compatibility decision.

## Pilot on the 0.11 development branch

1. Use one bilingual settings component in the Web demo. Keep the draft
   separate from the last confirmed values. Cancel preserves the draft,
   Reset restores the last save and Confirm updates it. Compare both views
   at matching states, then remove the raised scope on the same nodes.
   Use 320 and 1120 CSS px in light, dark, Acid and Nord. Keep the PNG files local.
2. Move the trial out of the example into the six styled components and
   copies. Keep shared tokens in the CLI stylesheet. Verify that the scoped
   Button build excludes modal styles and user utilities still win. Test
   an older stylesheet with no pilot tokens, plus hover, press, keyboard,
   invalid, disabled and busy states on the current one.
3. Measure every Button, Input and Switch size in a toolbar and inspector
   under all three densities. Limit the 32 px trial to medium controls under
   both Compact and the raised scope. Check both directions, touch targets
   and an effective 200% zoom before deciding what to retain.

### Raised treatment

The pilot uses `data-dxui-surface="raised"` at or below the theme
boundary. The optional CSS block defines the tokens where the palette is
known. Repeat the attribute on an inner palette if it needs its own edge,
thumb and focus colors. The component classes contain literal Tailwind
utilities with fallbacks for a pre-pilot stylesheet. Keep the same props
and copy the block when opting an older project in. Removing the attribute
restores the original presentation. Avoid snapshotting exact class strings.

| Part | Treatment inside the scope |
| --- | --- |
| Primary, Secondary, Destructive | Keep each solid semantic pair opaque on hover. Vary depth on enabled hover and press. |
| Outline, Dash, Ghost, Link, Soft | Only Outline gets raised depth. Dash keeps its dashed edge. Ghost, Link and Soft keep their transparent or tinted fills. |
| Badge | Use the control radius. Respect an explicit pill and all existing tone and border choices. |
| Card and Dialog | Use a 20 px surface radius and semantic edge. Keep border, dash and muted cards flat. The modal adds its own larger shadow. |
| Input | Align with the 10 px action radius. Normal fields use the stronger track color. Invalid fields retain the destructive border and ring. |
| Switch | Separate the off track from the page and use the primary foreground on the checked thumb. |

The expanded hover check caught Soft text at 4.21:1 on Valentine. The
raised variant uses a 12% primary tint on hover. The default keeps the
existing 20% tint for compatibility. The latter still needs review
before changing defaults. The check exempts disabled text and also tests
that a 1:1 thumb fails the separate 3:1 Switch check.

In the M232.2 scoped Button test the new input and utilities cost 4,738
gzip bytes of CSS, up 578 from M231.3. The broad scan cost 15,881 bytes.
Shared tokens have a cost even when a page never sets the attribute.
The scoped scan excludes the modal shadow and still resolves the loading
spinner, Touch floor and user padding. Compare again with
`npm run verify:scoped-css` after changing the input or selected sources.

### Density decision

Keep the size changes behind the raised scope. At 1120 CSS px the
inspector in `npm run verify:visual` produced these Chromium dimensions,
in CSS px, in both directions. Text button labels are the size names.
Button widths depend on the font and label. Inputs fill the remaining
column. The icon and Switch dimensions are independent of the labels.

| Component and sizes | Compact | Comfortable | Touch |
| --- | --- | --- | --- |
| Button Xs, Sm, Md, Lg | 37×28, 47×32, 55×32, 68×48 | 37×28, 47×32, 55×40, 68×48 | 48×48, 48×48, 55×48, 68×48 |
| IconSm, Icon, IconLg | 32×32, 32×32, 48×48 | 32×32, 40×40, 48×48 | 48×48, 48×48, 48×48 |
| Input Sm, Md, Lg | 185×32, 185×32, 185×48 | 185×32, 185×40, 185×48 | 185×44, 185×44, 185×48 |
| Switch Sm, Md, Lg | 36×20, 44×24, 52×28 | 36×20, 44×24, 52×28 | 36×20, 44×24, 52×28 |

Compact formerly measured the same as Comfortable. The smaller default
now saves 8 px per medium row. An explicit Md receives the same size.
Sm text, padding and Lg geometry remain deliberate size choices. A row
that includes a large control still needs space for its tallest member.
Without the raised scope Compact retains its previous geometry.

The 44×48 Touch buttons with 10 px corners missed three of nine points on
each of Xs, IconSm and Icon in an RTL probe. A 48 px minimum width fixed
those misses. A centered 52 px Switch column leaves room for the small
track's extended target, which had overflowed the column by 4 px.
At 320 px all 13 Touch controls passed nine taps each in both directions.
Checked Switch thumbs used to move beyond the right edge under RTL.
Mirror that translation at every density, including the default surface,
because the selected state must stay visible.

The inspector also passed at 200% CSS zoom inside a 640 px viewport.
This checks layout, icon centers and settled thumb positions. It does
not exercise OS scaling or a native WebView. After the density change the
Button CSS measured 4,818 bytes scoped and 16,002 broad with gzip.

### Cost for a single Button

Two release links per case with `npm run verify:delivery` gave the same
sizes. Compared with [M231.5](0088-selective-delivery.md#compact-merge-experiment),
WASM plus JS went from 210,833 to 211,106 gzip bytes in crate mode
(+273) and from 210,143 to 210,524 in copy mode (+381). JS stayed at
12,763 gzip bytes. The six copied files grew from 123,726 to 125,374
source bytes. Enabling all 102 features while still rendering just Button
added 60 gzip bytes compared with enabling only Button. An unused Dialog
added 51 bytes. Rendering Dialog added 30,711. CSS numbers above include
the scoped test application.
The delivery check disables app scanning to isolate library CSS.
