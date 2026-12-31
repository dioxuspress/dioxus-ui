## API 概览

- `Steps`
- `StepsOrientation`
- `Step`
- `StepStatus`
- `steps_class`
- `step_class`
- `step_track_class`
- `step_indicator_class`
- `step_label_class`

```rust
rsx! {
  Steps {
    Step { status: StepStatus::Complete, "Cart" }
    Step { status: StepStatus::Current, "Shipping" }
    Step { "Payment" }
  }
}
```

`StepStatus` 可取 `Complete`（主色实心圆）、`Current`（主色描边圆环）或 `Upcoming`（弱化样式，默认值）；连接线在当前步骤之前均显示为主色。步骤列表通过 CSS 计数器自动编号。默认方向为 `StepsOrientation::Horizontal`；设为 `Vertical` 时步骤呈纵向堆叠，标签显示在圆圈一侧。当前处于哪一步由应用自身控制。

详细说明适合纵向排列。把操作按钮放在列表外，并允许换行。仓库版的长标签会在步骤内换行，纵向标签跟随阅读方向对齐，横向圆圈会随可用空间缩小。如果一列已经放不下编号，请改用纵向布局。源码安装需同步 `steps.rs` 并重新构建 Tailwind。

## 无障碍说明

`Steps` 渲染为有序列表 `ol`，方便辅助技术朗读步骤总数与顺序。当前步骤设置 `aria-current="step"`，编号圆圈与连接线均标记为 `aria-hidden`。仓库版可在每个 `Step` 上设置 `lang: "zh"`，让已完成步骤附带视觉隐藏的“（已完成）”。只在父元素上设置语言不会切换这段文字。0.11.0 固定使用英文。应用需提供导航按钮或链接。若切换步骤时焦点留在操作按钮上，请通过状态区域提示当前步骤。
