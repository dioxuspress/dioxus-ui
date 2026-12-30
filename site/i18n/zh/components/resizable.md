## API 概览

- `ResizablePanelGroup`
- `ResizablePanel`
- `ResizableHandle`
- `LayoutOrientation`
- `ResizablePanelState`
- `resizable_clamp`
- `resizable_resize_pair`

## 尺寸调节

`ResizableHandle` 通过 `value` 接收其前方相邻面板的当前尺寸及上下限，并通过 `on_resize` 以百分比增量的形式上报拖拽或按键调节量。可配合 `resizable_resize_pair` 应用尺寸变更：

```rust
let mut panels = use_signal(|| {
  (ResizablePanelState::new(35.0, 20.0, 80.0), ResizablePanelState::new(65.0, 20.0, 80.0))
});

rsx! {
  ResizablePanelGroup {
    class: "h-40 text-sm",
    ResizablePanel { id: "files", class: "@container grid place-items-center", size: panels().0.size,
      span { class: "leading-none @max-[3rem]:[writing-mode:vertical-rl]", "文件" }
    }
    ResizableHandle {
      "aria-controls": "files",
      "aria-label": "调整文件面板宽度",
      "aria-valuetext": format!("{:.0}%", panels().0.size),
      value: panels().0.size,
      min: 20.0,
      max: 80.0,
      on_resize: move |delta| {
        let (first, second) = panels();
        panels.set(resizable_resize_pair(first, second, delta));
      },
    }
    ResizablePanel { class: "@container grid place-items-center", size: panels().1.size,
      span { class: "leading-none @max-[3rem]:[writing-mode:vertical-rl]", "编辑器" }
    }
  }
}
```

拖动分隔线或按 `Home` 和 `End`，观察两个面板。每个面板都有自己的 `@container`，宽度不足 `3rem` 时，只有该面板的标签转为竖排。重复使用示例时，请为每组分栏设置唯一的 `id`，并同步修改 `aria-controls`。

- 未禁用时，调节手柄是一个 `Tab` 停靠点。在水平分组中按 `ArrowRight` 与 `ArrowLeft` 会按 `step`（默认为 10）调整尺寸；在垂直分组中则使用 `ArrowDown` 与 `ArrowUp`。按 `Home` 与 `End` 会直接跳至 `min` 与 `max`。
- 按住鼠标主按键拖拽时会捕获指针并持续跟踪位移，位移比例相对于手柄的父容器计算，因此 `ResizableHandle` 必须是 `ResizablePanelGroup` 的直接子元素。当面板尺寸触及上下限停止缩放后，分割边线在指针回移时仍会与指针位置保持对齐。
- `aria-valuenow`、`aria-valuemin` 与 `aria-valuemax` 会同步映射 `value`、`min` 与 `max`。请通过 `aria-controls` 传入目标面板的 `id`，并设置 `aria-label`。
- 禁用的手柄不会上报任何尺寸变化，也会移出 `Tab` 焦点顺序。
- Touch 密度为分隔线两侧各预留 22 个 CSS 像素用于拖动。请把相邻按钮放在这一区域之外。0.11.0 的拖动区域会随文字放大，上下分栏时还会漏掉分隔线的右半边。更新后的组件和模板将拖动区域居中，在强制颜色模式下也能看到分隔线和键盘焦点。
- 分组容器、各面板及手柄均支持透传全局属性与元素属性。

## 无障碍说明

调节手柄遵循 APG 窗口分割器（window splitter）模式：渲染为带有数值属性的可聚焦分隔条。`aria-orientation` 描述的是分割线本身的走向，因此在左右并排的面板之间其值为 `vertical`。从右到左（RTL）分组布局、键盘一键折叠以及布局状态持久化由应用自行负责。
