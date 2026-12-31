## API 概览

- `Switch`
- `SwitchSize`（`Sm`、`Md`、`Lg`）
- `switch_class`
- `switch_sized_class`
- `switch_thumb_class`
- `switch_thumb_sized_class`

## 变更事件

```rust
let mut wifi = use_signal(|| false);

rsx! {
  Label { r#for: "wifi", "Wi-Fi" }
  Switch {
    id: "wifi",
    checked: wifi(),
    on_checked_change: move |checked| wifi.set(checked),
  }
}
```

`Switch` 是受控组件。点击开关、按下 `Space` 或 `Enter`，或点击其关联的 `Label`，都会以目标状态 `!checked` 调用 `on_checked_change`，由应用将其回传给 `checked`。禁用的开关不会触发该回调。

其他属性（如 `id`、`name`、`aria-label` 和 `aria-describedby`）会透传至底层按钮。按钮及其滑块圆点（thumb）会渲染 `data-state="checked"` 或 `"unchecked"`，以支持 `data-[state=checked]:` 样式变体。

## 无障碍说明

0.12 版关闭时用 `muted-foreground` 填充轨道，开启时用 `primary-foreground` 填充滑块。
可在开关上设置 `--dxui-track` 和 `--dxui-thumb` 覆盖默认配色。
强制颜色模式下，滑块使用系统按钮文字色 `ButtonText`，键盘焦点有独立轮廓。
已有源码副本请更新 `switch.rs` 并重新构建 Tailwind。

0.12 版中 `aria-checked` 立即更新，滑块用 200 毫秒移到目标位置。可在父节点设置
`--dxui-duration` 和 `--dxui-ease`。祖先元素设置 `data-dxui-motion="off"`
或系统要求减少动态效果时，滑块立即到位。

0.12 版开关选中后，滑块在从右向左的布局中移到左端。根字号为 16 像素时，三种密度下的轨道尺寸都是
36 × 20、44 × 24 和 52 × 28 CSS 像素。Touch 下请给居中的 44 像素点击区域留出空间。
使用 52 像素宽的列即可容纳三种尺寸。每行至少高 32 像素，行间距 12 像素，
并将开关居中。禁用开关与相邻的可用开关之间再留 12 像素，避免 WebKit 将
禁用开关边缘的轻触转给旁边的可用开关。

容器宽度小于 12 em 时，尺寸示例把标签移到开关下方。小于 14 em 时，通知设置示例把
开关放在标签和说明之间。安全提醒通过 `aria-describedby` 同时关联“必选”徽章和
说明文字。下方的计数只统计另外三个可选开关。

对于立即生效的设置项，请使用 `Switch` 开关语义；若值需要作为表单的一部分提交，请改用复选框（Checkbox）语义。

请为每个开关提供无障碍名称：可以使用 `for` 匹配开关 `id` 的 `Label`，或直接传入 `aria-label`。由于开关底层是按钮，不会随原生表单自动提交；如有需要，请根据同一状态额外渲染一个隐藏的 `input`。
