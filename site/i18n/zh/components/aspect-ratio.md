## API 概览

- `AspectRatio`
- `aspect_ratio_class`
- `aspect_ratio_style`

## 裁出正方形缩略图

```rust
rsx! {
  figure {
    AspectRatio { ratio: 1.0, class: "rounded-lg",
      img {
        class: "block size-full object-cover",
        src: "/coast.jpg",
        alt: "岩石岬角上的条纹灯塔",
      }
    }
    figcaption { "北海岸的日出" }
  }
}
```

将 `/coast.jpg` 和图片描述换成自己的内容。容器会在图片加载前按父级宽度预留空间。
`ratio` 等于宽度除以高度，例如 `4.0 / 3.0`。省略该属性，或传入零、负数、
NaN 或无穷值时，容器都采用 16:9。

`size-full` 让图片元素占满容器。`object-cover` 让图片等比缩放并裁去边缘。
页面示例中的正方形保留了灯塔，裁掉了太阳。如果需要显示完整画面，可改用
`object-contain`，容器内可能会留白。

## 无障碍说明

用 `alt` 描述裁切后看得到的内容。把 `figcaption` 放在同一个 `figure` 内、
`AspectRatio` 之后，图注就能在画面外换行，避免文字被裁掉。
