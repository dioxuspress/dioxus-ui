## API 概览

- `Separator`
- `SeparatorOrientation`
- `separator_class`

## 无障碍说明

默认的横线与容器等宽，通过 `role="separator"` 表示内容分组。
在并排的内容之间使用 `SeparatorOrientation::Vertical` 时，请给父容器设置明确的高度，
或直接用 `class: "h-[1em]"` 让竖线随字号缩放。只起视觉提示作用的分隔线
可设置 `decorative: true`，让读屏软件跳过。

0.12 版在强制颜色模式下使用系统文字色 `CanvasText`，装饰线省略
`aria-orientation`。更新本地源码后请重新生成 Tailwind 样式。
使用 0.11.0 时，可给分隔线的 `class` 添加
`forced-colors:[background-color:CanvasText]`。
