## API 概览

- `Avatar`（`size`、`shape`、`class`）
- `AvatarImage`（`src`、`alt`、`class`）
- `AvatarFallback`
- `AvatarGroup`
- `AvatarSize`（`Xs`、`Sm`、`Md`、`Lg`、`Xl`）
- `AvatarShape`（`Circle`、`Square`）
- `avatar_class`
- `avatar_styled_class`
- `avatar_image_class`
- `avatar_fallback_class`
- `avatar_group_class`

## 无障碍说明

将 `AvatarImage` 和 `AvatarFallback` 直接放在同一个 `Avatar` 内。当前源码在图片加载失败后显示首字母，新图片加载成功后恢复头像。使用已发布的 0.11.0 时，若没有可用图片，请只渲染备用内容。

头像用于识别身份时，请用 `alt` 提供姓名，并为备用内容提供相同的名称。若相邻文字已经写明姓名，可将 `alt` 设为空，并对辅助技术隐藏装饰性的首字母。在线、离开或离线状态也要用文字说明。
