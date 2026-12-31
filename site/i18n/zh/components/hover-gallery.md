## API 概览

- `HoverGallery`
- `HoverGalleryImage`
- `hover_gallery_class`

```rust
rsx! {
  HoverGallery {
    class: "aspect-4/3 w-full max-w-sm",
    images: vec![
      HoverGalleryImage::new("/camera-front.jpg", "相机正面和镜头"),
      HoverGalleryImage::new("/camera-top.jpg", "相机顶部和快门按钮"),
      HoverGalleryImage::new("/camera-back.jpg", "相机背面和取景屏"),
    ],
  }
}
```

## 选择预览图

按 Tab 键选中第二张图，再把指针移到第三个区域。移出画廊后会回到第二张图。
点击或轻触也能选图。图片按阅读方向排列。示例内置了三张相机插图，
复制后即可运行。使用自己的图片时，请替换上面示例中的路径和替代文本。

## 无障碍说明

每个区域都是原生按钮。当前源码使用图片替代文本和序号作为按钮名称。
`aria-pressed` 标记正在显示的图片，辅助技术只会读到这张图。
设置 `show_indicators: false` 可隐藏底部指示条，保留按钮。
系统偏好减少动态效果或祖先元素设置 `data-dxui-motion="off"` 时，图片直接切换。

已发布的 0.11.0 仍使用英文序号作为按钮名称，指针移出后会回到第一张图。
示例为该版本补充了焦点轮廓、隐藏图片和减少动态效果的样式。
