## API 概览

- `Skeleton`
- `skeleton_class`

## 布局与动效

用 `class` 让骨架的形状接近加载后的内容。给头像加上 `shrink-0`，把剩余空间留给文字。
文字占位条使用 `w-3/4` 这样的相对宽度，在窄屏上也能放得下。
动态列表和表格示例只需引入 `skeleton`。资料卡示例还用了 `button`，可手动切换加载前后的状态，无需网络请求。

在 `bg-muted` 背景上使用 0.11.0 时，建议给骨架设置 `class: "bg-muted-foreground/20"`。
后续版本默认使用这个颜色。要保留旧版颜色，可设置 `class: "bg-accent"`。
使用源码模式升级时，请更新 `skeleton.rs` 并重新构建 Tailwind。

系统开启减少动态效果，或祖先元素设置 `data-dxui-motion="off"` 时，骨架会停止闪动。
组件在 0.11.0 之后才内置了这项支持。使用 0.11.0 时，请保留示例容器上的
`--animate-pulse` 设置并重新构建 Tailwind。

## 无障碍说明

每个占位图形都带有 `aria-hidden="true"`。为整组内容保留一个 `role="status"` 元素来提示加载进度。
将它放在标有 `aria-busy="true"` 的区域外，内容就绪时清除忙碌状态。
