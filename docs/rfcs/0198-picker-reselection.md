# RFC 0198: Picker reselection

- Baseline `795ab180`, Dioxus 0.7.10
- Work in [M343](../../TODOs.md#m343-picker-reselection)

## Evidence

At 320 × 640 in the typed Date Picker, enter `02/29/2028` and
then `02/29/2027`. Open the calendar. February 29, 2028 is still
selected. Press Enter. The dialog closes but the field still says
2027 and has `aria-invalid="true"`. Choosing March 1 works.

In the Date Time Picker, start with `2028-02-29 18:07`, change
the year to 2027 and click the selected day in the wheel. The same
problem occurs. Moving the day up one step fixes the field.
Chrome 159 and WebKit 26.5 reproduced both cases in both languages.

## Decision for this version

The [typed input contract](0064-typed-date-input.md) keeps drafts
across unrelated renders. An input sees the same value on a
cancelled pick, a language switch and an explicit repeat pick.
Only the app knows which action the user took.

In the two examples, refresh the text field on an explicit repeat
pick. Test a key on the input alone. Keep the opener, calendar,
wheel and status mounted. Ordinary typing and changed selections
continue through the existing value prop. Avoid a new library prop
if both examples can do this on published 0.11.0.

## Acceptance

Check that the draft and error survive browsing, Escape and locale
changes. A repeat pick must restore the formatted date and clear
the error, including repeated edits. Test a different pick, clearing,
an out-of-range year and keyboard return. Verify the site in both
languages and check the copied and crate examples under strict CSP.

## Implementation

Each example puts the input at the root of its own `rsx!` block.
When the calendar or wheel emits the existing selection, the example
toggles a boolean key on that block. Dioxus then creates a fresh
input initialized from the selection. A different pick uses the
normal value update. Typing, opening, browsing and cancelling leave
the key alone.

The key also changes on an explicit repeat pick when the text was
already correct. That trade-off keeps the examples independent of
the input's parser and private draft. The label and id stay the same.
Apps that keep a handle to the input node need a fresh handle after
a repeat pick. No component API, copy template or dependency changed.
Existing apps can take the two updated examples independently.

## Browser results

The regression test failed on both M342 examples with the year
2027 still visible after confirming February 29, 2028. On M343,
`checkPickerReselection` runs twice for each example. It verifies
that the field returns to the formatted value, loses `aria-invalid`
and regains a solid border. Browsing into March and pressing Escape
preserves the invalid draft and returns focus to the opener.

The optimized site passed 288 combinations in Chrome 159 and 96 in
WebKit 26.5. Test both examples, languages, directions, all three
densities, 320 and 1366 px widths, normal and double text. Chrome
also tested light and dark forced colors. Repeat each edit with
keyboard or mouse activation, then tap. Change the selection,
check clearing and try an out-of-range year. The opener, day wheel
and selection status retained their DOM nodes.

At 375 px in both languages, type a partial date or time, switch
languages and finish typing. The same input retained the draft.
A repeat pick with Space on the date or a click on the selected
minute replaced only the field. Both browsers kept the label and
id intact and accepted another edit.

## Verification

Run `npm run verify:example-installs -- --run date_picker_input date_time_picker_wheel`
and repeat with `--copy`. Both local examples passed native
compilation, bilingual clipboard checks and Web verification under
strict CSP. Formatting, Clippy, all 802 workspace tests, registry,
template parity and `npm run verify` passed.

The optimized Pages PR run passed, including all 117 routes at
320 and 375 px in both languages. Copying both examples from
the site with the 0.11.0 crate and CLI produced eight standalone
apps across both languages. All passed the regression test in
Chromium 149 and WebKit 26.5 under strict CSP.

Compared with M342, the optimized site's combined JS, Wasm and CSS
grew from 1,843,061 to 1,844,461 bytes at gzip level 9. This includes
the bilingual instructions and downloadable code. The CSS file
stayed identical at 49,231 bytes.

The build still reported dx 0.7.12 with Dioxus 0.7.10 and the
`block` 0.1.6 compatibility warning. Touch and forced colors were
emulated. No physical devices, native WebViews or screen readers
were tested.
