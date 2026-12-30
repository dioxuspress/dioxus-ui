## API 概览

- `ColorPicker`
- `ColorPickerSize`
- `ColorSwatch`
- `ColorSwatchOption`
- `normalize_hex_color`
- `color_picker_class`
- `color_swatch_class`

```rust
let mut color = use_signal(|| "#2563EB".to_string());
let swatches = vec![
  ColorSwatchOption::new("蓝色", "#2563EB"),
  ColorSwatchOption::new("绿色", "#059669"),
  ColorSwatchOption::new("紫色", "#7C3AED"),
];

rsx! {
  ColorPicker {
    lang: "zh",
    "aria-label": "描边色十六进制值",
    picker_label: "选择描边色",
    size: ColorPickerSize::Sm,
    value: color(),
    swatches,
    on_value_change: move |next| color.set(next),
    on_value_commit: move |next| color.set(next),
  }
}
```

`size` 支持 `ColorPickerSize::Sm`（32px，与 `InputSize::Sm` 及 `NumberInputSize::Sm` 对齐，适合紧凑属性检查器）与 `ColorPickerSize::Md`（40px 默认高度）。输入过程中组件保留未输完的草稿（如 `"#25"`）不中断光标，对非法非空值自动标记 `aria-invalid="true"`；有效十六进制编辑与原生取色器拖拽触发 `on_value_change` 实时预览，而色板点击、原生取色器 `change`、`Enter` 与失焦则统一规范为大写 `#RRGGBB` 并触发 `on_value_commit`（方便记录单条 Undo 快照）。设置 `allow_empty: true` 可允许清空为 `""` 以恢复主题继承色。

父组件回传实时预览值时，输入框保留草稿和光标。例如输入 `#abc` 会预览 `#AABBCC`，此时仍能继续输入到 `#abcdef`。按回车后显示 `#ABCDEF`，没有新编辑时再失焦不会重复提交。父组件传入其他值会重置草稿。非法的非空文本保留供修改，未开启 `allow_empty` 时清空并失焦会恢复父组件的值。

## 无障碍说明

在示例里按 Tab 从蓝色移到绿色。蓝色色点外的圆圈表示当前选中项，绿色按钮外的轮廓表示键盘焦点。按空格选中绿色。启用强制颜色时，色点、预览和已应用色样保留实际颜色，控件使用系统配色。单独使用 `ColorSwatch` 且省略文字时，请提供 `aria-label`。

普通模式的焦点环优先使用 `--dxui-focus`，未设置时使用 `--foreground`。无效字段保留错误色。输入行和色板遵循系统的减少动态效果设置和 `data-dxui-motion="off"`。这些改动和圆角色块的方形触控区域将在 0.11.0 之后提供。

在 `UiDensity::Touch` 下，两种尺寸的输入行高度至少为 48 px。原生取色按钮和十六进制输入框各自保留至少 44 px 的触控区域。放大文字时取色按钮保持正方形，窄列内的间距会收紧。输入法选词期间按回车不会提交颜色。使用源码副本时请同步更新 `color_picker.rs` 和 `density.rs`，再重新构建 Tailwind。

在 ColorPicker 上设置 `lang: "zh"`，色板组的无障碍名称会变为“预设颜色”。请另行提供中文色块名称和 `picker_label`。

原生 `<input type="color">` 通过 `picker_label`（默认 `"Pick color"`）提供独立无障碍名称，`aria-label`、`id` 等透传属性落在 `#RRGGBB` 文本输入框上，确保两个控件均有清晰读屏标识。预设色板放置在 `role="group"` 容器内，每个色块为带有 `aria-pressed="true|false"` 与装饰性圆点（`aria-hidden="true"`）的原生 `<button type="button">`，并遵循触控密度规范（[RFC 0078](../../../../docs/rfcs/0078-touch-density.md)）与无 `'unsafe-eval'` CSP 策略（[RFC 0086](../../../../docs/rfcs/0086-color-picker-and-toolbar-workbench-primitives.md)）。
