## API 概览

- `InputGroup`
- `InputGroupAddon`
- `InputGroupControl`
- `InputGroupAction`
- `InputGroupAddonPosition`
- `input_group_class`
- `input_group_addon_class`
- `input_group_control_class`
- `input_group_action_class`

## 无障碍说明

示例中按下「清空」会清空搜索框并禁用按钮。通过 `onmounted` 保存输入框引用，再调用 `set_focus(true)` 将焦点交还搜索框，即可继续输入。用户名示例在本地保留了 `taken`，换一个名字即可消除错误。

`InputGroup` 将实际的输入控件交由应用自行传入，从而完整保留原生输入框语义。请为组合输入框配对 `Label`；对于装饰性前后缀插件（addon），请视情况使用纯文本或添加 `aria-hidden`。`InputGroupAction` 渲染接收 `onclick` 并透传其他属性的原生按钮；仅包含图标的操作按钮需由应用提供 `aria-label`。
