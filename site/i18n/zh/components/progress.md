## API 概览

- `Progress`（`value`、`max`、`variant`、`size`、`class`、`indicator_class`）
- `ProgressVariant`（`Default`、`Success`、`Warning`、`Destructive`、`Info`）
- `ProgressSize`（`Xs`、`Sm`、`Md`、`Lg`）
- `progress_class`
- `progress_sized_class`
- `progress_indicator_class`
- `progress_indicator_variant_class`

可以直接用文件数表示进度。已上传 5 个文件中的 3 个时，传入 `value: 3.0` 和 `max: 5.0`，并用 `aria-valuetext` 说明文件数。

上传示例通过 `indicator_class: "duration-[var(--dxui-duration-fast,135ms)] ease-[var(--dxui-ease,ease-out)]"` 让填充动画与按钮使用同一组时长和缓动设置。上传过程中移除文件时，进度条可以中途反向。无论是否开启动效，文件数和无障碍进度值都会立即更新。

0.12 版遇到零、负数或非有限上限时，会显示上限为 100 的空进度条。超出范围的值取最近的边界，NaN 计为零。填充从行首开始，遵循系统减少动态效果设置和 `data-dxui-motion="off"`，并在强制配色下使用系统色。源码安装请同步 `progress.rs` 并重新构建 Tailwind。使用 0.11.0 时请先校验范围，该版本在两种书写方向中都从左侧填充。

## 无障碍说明

Progress 使用带有进度值属性的 `role="progressbar"`。当用户需要了解具体是哪项任务正在推进时，请在周围提供说明文本。

ARIA 规范要求进度条必须具有无障碍名称。`Progress` 支持透传 `aria-label`、`aria-labelledby` 和 `aria-valuetext` 等属性（参见 [RFC 0038](../../../../docs/rfcs/0038-form-control-naming.md)）。
