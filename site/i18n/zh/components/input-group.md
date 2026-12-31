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

下一版会在强制颜色模式下用外框标出焦点所在的输入组。从搜索框按 Tab 移到「清空」时，按钮内侧会多一圈轮廓线。前后缀和按钮默认与输入框等高。需要较小的按钮时，可以指定高度并添加 `self-center`。

焦点线默认使用主题前景色，可在祖先元素上设置 `--dxui-focus` 自定义颜色。校验失败时，输入组外圈仍使用错误色。开启系统的「减少动态效果」或在祖先元素设置 `data-dxui-motion="off"`，即可关闭输入组和按钮的颜色过渡。

触控模式下，输入组的默认圆角最大为 4 像素，以免裁掉按钮边角的点击区域。仍可通过 `class` 自定义圆角。使用 0.11.0 源码副本的项目需要更新 `input_group.rs` 并重新构建 Tailwind。

示例中按下「清空」会清空搜索框并禁用按钮。通过 `onmounted` 保存输入框引用，再调用 `set_focus(true)` 将焦点交还搜索框，即可继续输入。用户名示例在本地保留了 `taken`，换一个名字即可消除错误。

`InputGroup` 将实际的输入控件交由应用自行传入，从而完整保留原生输入框语义。请为组合输入框配对 `Label`；对于装饰性前后缀插件（addon），请视情况使用纯文本或添加 `aria-hidden`。`InputGroupAction` 渲染接收 `onclick` 并透传其他属性的原生按钮；仅包含图标的操作按钮需由应用提供 `aria-label`。
