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
