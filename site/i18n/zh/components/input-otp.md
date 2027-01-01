## API 概览

- `InputOtp`
- `InputOtpGroup`
- `InputOtpSlot`
- `InputOtpSeparator`
- `InputOtpHiddenInput`
- `InputOtpInputMode`
- `OtpSlotState`
- `otp_slots`
- `otp_slots_with_disabled`
- `otp_is_complete`
- `otp_insert_char`
- `otp_insert_char_filtered`
- `otp_delete_char`
- `otp_apply_paste`
- `otp_apply_paste_filtered`
- `otp_next_index`
- `otp_previous_index`
- `otp_clamp_value`
- `input_otp_sanitize`
- `input_otp_class`
- `input_otp_group_class`
- `input_otp_slot_class`
- `input_otp_separator_class`
- `input_otp_hidden_input_class`

## 值变更处理

`InputOtp` 内部维护验证码字符串状态（参见 [RFC 0077](../../../../docs/rfcs/0077-component-owned-state.md)）。传入验证码长度 `length` 后，组件会从 `default_value` 初始化，或在应用受控管理时跟随 `value`，并在每次变更时携带清洗后的验证码调用 `on_value_change`。每个 `InputOtpSlot` 展示对应 `index` 位置上的字符，而 `InputOtpHiddenInput` 负责接收键盘输入：

```rust
rsx! {
  Label { r#for: "code", "验证码" }
  InputOtp { length: 6, on_value_change: move |code: String| verify(&code),
    InputOtpGroup { class: "min-w-0 flex-1",
      for index in 0..6 {
        InputOtpSlot { key: "{index}", index, class: "min-w-0 flex-1" }
      }
    }
    InputOtpHiddenInput { id: "code" }
  }
}
```

- `input_otp_sanitize` 仅保留当前输入模式允许的字符，并截断至 `length` 长度。`Numeric` 模式仅保留 ASCII 数字，`Text` 模式保留字母和数字，因此粘贴 `123-456` 会自动清洗为 `123456`。
- 输入、粘贴和删除都遵循原生输入框的光标位置和选区。按 Tab 键返回时，浏览器可能会全选验证码，此时按 `Backspace` 会清空整串。在从左到右排列的示例中，先按 `→` 移到末尾，再按 `Shift+←` 即可只选中末位。如果输入框从右到左排列，可以在末尾按 `Shift+→`。
- 在当前源码中，点按数字格左半边可在该位前插入，点按中央或右半边可在该位后插入。从右到左排列时左右互换。点按分隔符会把光标放在两组之间，点按任意空格会移到已输入内容的末尾。0.11.0 仍按透明输入框里的文字间距定位。
- 第一个空格处于激活态。验证码填满后，最后一格处于激活态。根组件上的 `disabled` 和 `invalid` 会作用于所有数字格及原生输入框。单个数字格上的 `disabled` 仅禁用该格。
- 所有子组件必须位于 `InputOtp` 内部；否则它们不会渲染任何内容，并会在日志中提示缺失的根组件。
- 页面脚本会在 Dioxus 读取原生输入框值之前先行过滤非法字符，因此被拒绝的字符绝不会残留在输入框内导致需要多按一次 `Backspace` 才能删除。
- 当前源码中，在 `1234` 的 `3` 前粘贴 `5-`，光标会停在 `5` 后面。接着输入 `9` 可得到 `125934`。即使已填满，编辑后仍只保留前 `length` 个有效字符。0.11.0 在过滤字符后会把光标移到末尾。
- 禁用状态下的输入框不会触发任何事件。

## 无障碍说明

建议将 `InputOtp` 与可见的 `Label` 以及应用维护的描述或错误提示文本搭配使用。可通过 `aria-labelledby` 或 `id` 配合 `Label` 为输入框命名；根组件与隐藏输入框均支持透传全局属性。`InputOtpHiddenInput` 渲染带有 `inputmode` 和可选 `autocomplete="one-time-code"` 的原生文本输入框，使表单、屏幕阅读器和移动端验证码键盘都能访问真实的输入控件。

将原生输入框放在 `InputOtp` 内部，让它覆盖所有数字格。点按任意一格，都会聚焦到同一个输入框。数字格负责显示数字、光标和选区。校验、提交和重发倒计时由应用处理。

按 Tab 键进入验证码输入框时，整组数字外围会出现焦点轮廓。四周各留出 6 像素，避免滚动容器裁掉轮廓。移开焦点后，激活的数字格仍会高亮。可以用 `--dxui-focus` 自定义轮廓颜色，默认沿用 `--foreground`。使用 0.11.0 时，请保留示例中 `InputOtp` 上的焦点样式。

输入框获得焦点时，选中的格子会对调文字和背景颜色。强制颜色模式下使用系统选区配色。描边环仍标记第一个空格，填满后标记最后一格。

取消选择后，一条静止的竖线会标出插入位置。在示例里输入 `1234`，从末尾按一次 `←`，竖线会从第一个空格中央移到 `4` 前面。此时输入 `9` 会得到 `12394`。填满后，竖线能区分最后一位的前后两个位置。移开焦点后，光标和选区高亮都会消失。已发布的 0.11.0 组件库和 CLI 尚未提供这两项提示。使用源码拷贝时，需更新 `input_otp.rs` 并重新构建 Tailwind。

## 纯函数辅助工具

`otp_insert_char_filtered`、`otp_delete_char`、`otp_apply_paste_filtered`、`otp_next_index` 和 `otp_previous_index` 仍保留导出，供自行构建独立单槽输入框的应用使用。

## 移动端说明

用 `r#for` 和 `id` 关联 `Label` 与 `InputOtpHiddenInput`，点击标签即可聚焦验证码输入框。窄屏下可为分组和槽位设置 `min-w-0 flex-1` 来平分可用宽度。触控模式下，覆盖所有槽位的原生输入框仍至少有 44 像素高。

处理纯数字验证码时，请将 `InputOtpHiddenInput` 与 `InputOtpInputMode::Numeric` 搭配使用。`autocomplete` 默认值为 `one-time-code`；若应用不希望启用平台原生的短信验证码自动填充，请传入 `None`。

请保留原生输入框的正常不透明度。0.12.0 使用的 `opacity-0` 可能导致 iPhone Safari 不显示“粘贴”菜单。当前源码只将输入框的文字、光标和选区设为透明。使用源码拷贝时，先用 `dxui diff input-otp` 检查差异，再更新 `input_otp.rs` 并重新构建 Tailwind。

## 质量门禁

M32 里程碑已通过 crate 单元测试、注册表文档检查、feature 编译检查、生成的源码拷贝夹具冒烟测试以及 Web/Desktop 示例冒烟输出验证了 `InputOtp`。
