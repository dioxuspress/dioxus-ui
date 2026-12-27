# RFC 0099: Bilingual Choices

- Baseline: `611092e7`, Dioxus 0.7.10, published Web consumers on 0.11.0
- Work: [M244](../../TODOs.md#m244-bilingual-choices)

## Reproduction

At 320 px in the optimized M243 site, choose Touch and click 20 px
below the center of Email. Chromium checks Push instead. The same
press on Free leaves Pro selected and pressing the small switch
toggles Wi-Fi. Consecutive centers are 28, 28 and 34 px apart. The
checkbox sizes and billing periods also collide when they wrap.
The settings and card rows pass the same test.

The [Touch decision](0078-touch-density.md#impact) anticipated overlapping
targets. Both WebKit and Chromium report a 44 px pseudo-element even for
the failing rows. Measuring its height alone misses the error. Repeating
the Free test with the two buttons directly in the default grid and the
default 8 px gap still hits Pro. A 28 px gap between 16 px buttons hits
Free. Verify this separately on rendered crate and source components.

## Decisions for this version

1. Reserve 44 px between control centers under Touch. In compact rows with
   a 12 px gap, a 32 px minimum row height is sufficient. Keep the visible
   sizes and other densities. Preserve IDs when translating both checkbox
   examples. Test the native mixed state, disabled neighbor and add-on count.
2. The library owns the default RadioGroup grid. Give it a 28 px Touch
   gap in both axes before applying caller classes. Keep explicit gaps,
   the class helper and other densities compatible. Exercise direct
   items, keyboard navigation and disabled neighbors in both installs.
   Check the checkout block's explicit shipping rows too.
3. Apps own custom layouts. Make vertical and wrapping radio rows work
   with 0.11.0 and the development version. Keep stable values and one
   tab stop in controlled and uncontrolled groups. Translate group names,
   descriptions, price units and summaries along with labels.
4. Keep the switch track sizes and the settings card layout. Test label
   and keyboard activation, optional channel counts including zero and
   one, and the required security setting across language changes.

## Acceptance

Use the existing nine-point `hitGrid` browser check on all seven examples
in both languages at 320 px, including disabled controls. Click the edge
that used to activate a neighbor and verify state. Exercise the same
checks on the optimized Pages artifact and test isolated copied examples
and crate installs under strict CSP. Record bundle cost and tested
platforms. Revisit the shared hit area only if the checks still fail on
properly spaced controls. No new public props or dependencies are needed.

## Checkout reproduction and result

Create a fresh Dioxus Web app, run `dxui init --copy` and `dxui add checkout`
and wrap `CheckoutBlock` in `DensityProvider` with `UiDensity::Touch`.
Compile the generated Tailwind input. At 390 px in Chromium, the lower
three points on Standard hit Express. A click at the bottom midpoint
changed the demo total from $84 to $96. The block sets its own `gap-3`
so the library default alone cannot fix it.

Applying `density_control_class(use_density())` to the shipping rows
keeps that gap. In a second fresh installation under strict CSP, all
nine points on Standard hit Standard at 320, 390 and 1280 px. Clicking
the lower midpoint kept the total at $84 and ArrowDown selected Express
at $96. Existing source copies need to adopt this change separately.
