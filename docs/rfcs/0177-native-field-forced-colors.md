# RFC 0177: Native fields in forced colors

- Baseline `629f27e0`, Dioxus 0.7.10
- Work in [M322](../../TODOs.md#m322-native-fields-in-forced-colors)

## Evidence

In Chromium 149 emulate forced colors on the optimized site and
focus the first enabled Input, Textarea, Native Select and File Input
in their example previews. Each matches `:focus-visible`. The browser
removes the shadow and each field sets its outline to `none`. Only
the color of the 1 px border changes. Switch keeps a solid outline
in the same browser and palette.

## Decision for this version

Use Switch's `focus-visible:outline-hidden` on the four native fields.
The transparent outline lets the system show keyboard focus when
it suppresses shadows. Keep the normal theme ring, invalid state,
native events, density rules and app classes. No script is needed.

Input, Textarea and Native Select each maintain two copies of the
same default focus and invalid styles. Use their existing sized
helpers for every size, including the public default helpers. This
changes the order of the default classes. Keep user overrides last.
File Input already has one class path. Update the four independent
copy templates with the crate so installing one field still works.

## Acceptance

Fail the Rust and browser checks on the old classes first. Check
the keyboard outline in light and dark forced colors, including
invalid fields, Soft and Ghost. Compare normal rings, sizes, Touch
targets, large text, user overrides and English and Chinese previews.
Verify isolated installs in both modes, scoped CSS, workspace checks,
hydration, strict CSP and the optimized site.
