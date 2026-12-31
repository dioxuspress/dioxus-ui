# Avatar

Avatar displays a user or entity image with a fallback part for initials or
short labels.

## Source Copy

```bash
dxui add avatar
```

## Crate Feature

```toml
dioxus-shadcn = { version = "0.11", default-features = false, features = ["avatar"] }
```

## API Surface

- `Avatar` (`size`, `shape`, `class`)
- `AvatarImage` (`src`, `alt`, `class`)
- `AvatarFallback`
- `AvatarGroup`
- `AvatarSize` (`Xs`, `Sm`, `Md`, `Lg`, `Xl`)
- `AvatarShape` (`Circle`, `Square`)
- `avatar_class`
- `avatar_styled_class`
- `avatar_image_class`
- `avatar_fallback_class`
- `avatar_group_class`

## Accessibility Notes

Place `AvatarImage` and `AvatarFallback` directly inside the same
`Avatar`. The current source shows the initials on error and the
photo again after a successful load. With published 0.11.0, render
only the fallback when a photo is unavailable.

Use meaningful `alt` text when the avatar communicates identity. Use an empty
`alt` value when the surrounding text already names the person or object.
Give the fallback the same name or label the whole frame and hide
decorative initials. Include text for online, away and offline states.
