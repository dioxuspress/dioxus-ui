# RFC 0094: Overlay Appearance and Motion

- Status: Planned for M238 and M239
- Baseline: `91c4dceb` on the 0.11 development branch, Dioxus 0.7.10
- Work: [M238](../../TODOs.md#m238-overlay-appearance) and [M239](../../TODOs.md#m239-overlay-motion-and-preview)

## Current gaps

A Compact Select in the [theme scope](0093-raised-fields-and-theme-preview.md)
can have a 14 px trigger and a 6 px list. The list still uses the stock edge
and shadow. Drawer, Sheet and AlertDialog share Dialog's focus handling but
skip its depth and exit behavior. The theme form replaces its controls with
a static summary, so there is no way to compare a popup, a modal and an
instant close in the same palette.

## M238

Use the existing control radius for compact menus and lists. Use the surface
radius for padded cards and centered modals. Keep Sheet flush with the
viewport and round only the top of Drawer. Reuse the raised edge, focus and
shadow tokens with the original Tailwind values as fallbacks. Keep default
placement, scroll constraints, item spacing, overrides and selection logic.

Cover all nine anchored popover panels in the dropdown, context menu,
menubar, select, combobox, popover, hover card, date and date-time pickers.
Submenus use the same content helpers. Keep the separate site navigation
layouts, unbordered tooltips and picker inputs outside this change.
Use the existing module scans and source templates. Adding a component
must not pull in other panels. Test rendered SSR under scoped, broad and
pre-raised CSS in `npm run verify:scoped-css`. Compare default, raised,
custom corners and explicit Tailwind overrides. Remeasure Button alone.

### Measurements

The 12-panel SSR fixture includes a second Popover with explicit flat
styles. Before the change all rounded panels kept 6 px with the raised
scope. The seven compact ones now measure 10 px, the two padded cards
and AlertDialog measure 20 px, and Drawer has 20 px top corners. Setting
the two variables to 14 and 28 px also passes. Sheet stays square. The
flat Popover keeps its transparent border, square corners and no shadow.
Removing the raised block restored the default appearance in every case.

| Fixture | Scoped CSS, gzip bytes | Broad CSS, gzip bytes |
| --- | ---: | ---: |
| Button alone | 4969 | 16236 |
| Five form controls | 5367 | 16213 |
| Twelve panel features | 6944 | 16213 |

These figures precede the M239 lifecycle changes. The field fixture
grew by 40 bytes because Select and Combobox include their own panels.
The Button-only scan stayed at the [M237 result](0093-raised-fields-and-theme-preview.md#field-results).

## M239

1. Extend the [Dialog lifecycle](0090-motion-and-lifecycle.md) to the
   other three modals. Fade the backdrop and content in place so fixed
   descendants retain viewport positioning. Close immediately for focus,
   scroll lock, assistive technology and pointer events. No JS timer or
   animation dependency. Check normal, interrupted, zero, reduced and
   unsupported motion in Chromium and WebKit with `npm run verify:motion`.
   Keep all four sides attached during a Sheet exit. Test composing Escape
   and nested and unmounted content under strict CSP.
2. In the bilingual theme guide keep the project form mounted. Let readers
   choose a bottom Drawer or side Sheet from a Dropdown and open the same
   draft there. Explicitly label the panel choice. Add local motion opt-out
   to the preview and exported Rust. Leave system reduction in control.
   Reset appearance without losing edits. Exercise keyboard entry, focus
   return, narrow screens, long text, language changes, clipboard and
   accessibility in the built Pages artifact. Record actual transfer costs.

The existing components already own open state and focus. Reconsider a
separate motion component under the [demand test](../roadmap.md#motion-demand)
when two consumers require shared lifecycle logic beyond a CSS transition.
This work needs no new public component or route.
