## API 概览

- `Mask`（`shape`、`half`、`class`）
- `MaskShape`（`Squircle`、`Circle`、`Square`、`Diamond`、`Triangle`、`Triangle2`、`Triangle3`、`Triangle4`、`Pentagon`、`Hexagon`、`Hexagon2`、`Decagon`、`Star`、`Star2`、`Heart`）
- `MaskHalf`（`None`、`First`、`Second`）
- `mask_class`
- `mask_style`

```rust
rsx! {
  Mask { shape: MaskShape::Heart, class: "size-16 bg-primary/15",
    img { src: "/avatar.png", alt: "Profile", class: "size-full object-cover" }
  }
}
```

## 半幅填充

外层背景会铺满整个形状。把填充色放到子元素上，裁剪后另一半就能露出底色或保持透明。当前源码中，`First` 保留文字起始侧，`Second` 保留末尾侧。已发布的 0.11.0 始终按左半和右半裁剪。

```rust
rsx! {
  Mask { shape: MaskShape::Star, half: MaskHalf::First, class: "size-12 bg-muted",
    "aria-hidden": "true",
    span { class: "block size-full bg-primary" }
  }
}
```

## 无障碍说明

`Mask` 仅提供纯视觉裁剪，不会添加额外 ARIA 角色。请为内部图片提供准确的 `alt` 文本，若仅作装饰用途则标记 `aria-hidden="true"`。
