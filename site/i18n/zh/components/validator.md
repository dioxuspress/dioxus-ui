## API 概览

- `Validator`
- `ValidatorHint`
- `ValidatorState`（`Neutral`、`Valid`、`Invalid`）
- `validator_class`
- `validator_hint_class`

应用负责校验。示例中的包名只读，邮箱可编辑。输入 `ada@example.org` 可以看到通过状态，清空后回到中性状态。Web 示例只检查浏览器认可的邮箱格式，无法确认邮箱是否存在。

只需检查必填项时，可以直接使用原生输入框。

```rust
let mut name = use_signal(String::new);
let missing = name.read().is_empty();
let state = if missing { ValidatorState::Invalid } else { ValidatorState::Valid };
rsx! {
  Validator { state,
    label { r#for: "contact", "联系人" }
    input {
      id: "contact",
      required: true,
      value: name(),
      oninput: move |event| name.set(event.value()),
      "aria-invalid": missing.to_string(),
      "aria-describedby": "contact-hint",
    }
    ValidatorHint { id: "contact-hint", state,
      if missing { "请填写联系人姓名。" } else { "已填写姓名。" }
    }
  }
}
```

## 无障碍说明

`ValidatorHint` 在校验失败时会设置 `role="alert"`。将提示的 `id` 关联到输入框的 `aria-describedby`，并同步更新控件的错误状态。使用 `Input` 组件时传入 `invalid`，它会设置 `aria-invalid`。
