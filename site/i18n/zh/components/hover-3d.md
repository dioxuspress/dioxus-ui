## API 概览

- `Hover3D`
- `Hover3dIntensity`（`Subtle`、`Default`、`Strong`）
- `hover_3d_class`
- `hover_3d_surface_class`
- `hover_3d_transform`

```rust
rsx! {
  Hover3D { intensity: Hover3dIntensity::Default, class: "w-72",
    Card {
      CardBody {
        CardTitle { "3D Tilt Card" }
        p { "Move your pointer across the surface." }
      }
    }
  }
}
```

## 无障碍说明

开发版根据指针在外框中的位置计算九个感应区。卡片内的按钮和链接可直接响应点击与键盘操作。
触摸操作不会触发倾斜。系统要求减少动态效果或祖先元素设置 `data-dxui-motion="off"` 时，
倾斜和高光都会关闭。
