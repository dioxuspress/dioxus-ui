# Validator

Validator wraps form controls to highlight validation state (`Neutral`, `Valid`, `Invalid`) and pair them with an accessible `ValidatorHint` message.

## Source Copy

```bash
dxui add validator
```

## Crate Feature

```toml
dioxus-shadcn = { version = "0.13", default-features = false, features = ["validator"] }
```

## API Surface

- `Validator`
- `ValidatorHint`
- `ValidatorState` (`Neutral`, `Valid`, `Invalid`)
- `validator_class`
- `validator_hint_class`

The app supplies the validation result. In the live example the package
name is read-only. Enter `ada@example.org` to see a valid state and clear
the email to see the neutral state. The Web example checks the browser's
email format rules. It cannot confirm mailbox ownership.

A required name only needs a native input and a local check.

```rust
let mut name = use_signal(String::new);
let missing = name.read().is_empty();
let state = if missing { ValidatorState::Invalid } else { ValidatorState::Valid };
rsx! {
  Validator { state,
    label { r#for: "contact", "Contact name" }
    input {
      id: "contact",
      required: true,
      value: name(),
      oninput: move |event| name.set(event.value()),
      "aria-invalid": missing.to_string(),
      "aria-describedby": "contact-hint",
    }
    ValidatorHint { id: "contact-hint", state,
      if missing { "Enter a name." } else { "Name entered." }
    }
  }
}
```

## Accessibility Notes

`ValidatorHint` sets `role="alert"` for an invalid field. Reference the
hint's `id` with `aria-describedby` on the control. Keep its invalid
state in sync with the wrapper. When using `Input`, pass `invalid` and
it will set `aria-invalid`.
