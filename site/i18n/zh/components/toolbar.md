## API 概览

- `Toolbar`
- `ToolbarGroup`
- `ToolbarButton`
- `ToolbarToggle`
- `ToolbarSeparator`
- `toolbar_class`
- `toolbar_group_class`
- `toolbar_button_class`
- `toolbar_separator_class`
- `NavigationOrientation`

```rust
let mut grid = use_signal(|| true);

rsx! {
  Toolbar { "aria-label": "Canvas controls",
    ToolbarGroup { "aria-label": "History",
      ToolbarButton { "Undo" }
      ToolbarButton { "Redo" }
    }
    ToolbarSeparator {}
    ToolbarGroup { "aria-label": "View",
      ToolbarToggle {
        pressed: grid(),
        onclick: move |_| grid.set(!grid()),
        "Grid"
      }
      ToolbarButton { "Fit" }
    }
  }
}
```

`Toolbar` 默认水平排列（`NavigationOrientation::Horizontal`），支持开启循环漫游（`looping`，默认 `true`）。一次性动作（如撤销、缩放、适应画布）使用 `ToolbarButton`，持久开关状态（如网格、加粗）使用 `ToolbarToggle`。`ToolbarSeparator` 会根据父级工具栏方向自动设置垂直于主轴的 `aria-orientation`（水平工具栏内为 `"vertical"`，垂直工具栏内为 `"horizontal"`），所有子部件均支持 `..attributes` 透传。

## 无障碍说明

`Toolbar` 渲染 `role="toolbar"` 与 `aria-orientation`，基于漫游焦点运行时将全部可用按钮折叠为单个 `Tab` 停留点：水平模式下通过 `ArrowRight`/`ArrowLeft`（在 RTL 下自动镜像）、垂直模式下通过 `ArrowDown`/`ArrowUp` 以及 `Home`/`End` 在控件间移动焦点。动作按钮刻意不设置 `aria-pressed`，开关按钮暴露 `aria-pressed="true|false"`；请为 `Toolbar` 和 `ToolbarGroup` 传入 `aria-label` 或 `aria-labelledby`（参见 [RFC 0040](../../../../docs/rfcs/0040-composite-widget-names.md) 与 [RFC 0086](../../../../docs/rfcs/0086-color-picker-and-toolbar-workbench-primitives.md)）。
