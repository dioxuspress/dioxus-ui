use dioxus::prelude::*;
use dioxus_shadcn::{
  Button, ButtonSize, ButtonVariant, CardActions, CardActionsJustify, CardBody, CardDescription,
  CardLayout, CardMedia, CardSize, CardSurface, CardTitle, CardVariant,
};

#[component]
pub fn CardMediaDemo(#[props(default)] zh: bool) -> Element {
  let prints = if zh {
    [
      ("海岬日出", "第一缕光越过灯塔。"),
      ("雪线", "松林尽头，群峰初雪。"),
      ("松湾", "一叶白帆驶入峡湾。"),
      ("月升", "月光洒在沙丘上。"),
    ]
  } else {
    [
      ("First light", "Dawn at the lighthouse."),
      ("Snowline", "Fresh snow above the pines."),
      ("Pine bay", "A sail drifts into the fjord."),
      ("Moonrise", "Silver light on the dunes."),
    ]
  };
  let mut saved = use_signal(|| [false; 4]);
  let action = "h-auto max-w-full gap-1.5 px-2 py-1.5";
  let count = saved.read().iter().filter(|flag| **flag).count();

  rsx! {
    div { class: "@container w-full wrap-anywhere", lang: if zh { "zh" } else { "en" },
      div { class: "grid grid-cols-1 gap-4 @[38em]:grid-cols-2",
        for (index, (title, detail)) in prints.into_iter().enumerate() {
          CardSurface {
            key: "{index}", variant: CardVariant::Border, size: CardSize::Sm,
            layout: match index {
              2 => CardLayout::Side,
              3 => CardLayout::ImageFull,
              _ => CardLayout::Vertical,
            },
            class: match index {
              2 => "@container/card flex-wrap",
              3 => "min-h-48",
              _ => "flex flex-col",
            },
            // Include the narrow side layout and stronger scrim for 0.11.0 copies.
            CardMedia {
              inset: index == 1,
              class: match index {
                1 => "px-[min(6%,1rem)]",
                2 => "relative min-h-[min(9rem,60cqi)] @max-[24rem]/card:w-full!",
                3 => "[&>div]:bg-foreground/85!",
                _ => "",
              },
              {landscape(index)}
            }
            CardBody {
              class: if index == 1 { "items-center text-center px-[min(6%,1rem)]" } else { "min-w-0 px-[min(6%,1rem)]" },
              CardTitle { class: "leading-tight", "{title}" }
              CardDescription { class: if index == 3 { "text-current" } else { "" }, "{detail}" }
              CardActions {
                class: "mt-auto pt-2",
                justify: if index == 1 { CardActionsJustify::Center } else { CardActionsJustify::End },
                Button {
                  size: ButtonSize::Sm,
                  variant: if index == 3 { ButtonVariant::Secondary }
                    else if saved()[index] { ButtonVariant::Primary }
                    else { ButtonVariant::Outline },
                  class: if index == 3 { "{action} hover:bg-secondary hover:underline" }
                    else if saved()[index] { "{action} hover:bg-primary hover:underline" }
                    else { "{action}" },
                  "aria-label": if zh { "收藏《{title}》" } else { "Save {title}" },
                  "aria-pressed": saved()[index].to_string(),
                  onclick: move |_| saved.write()[index] ^= true,
                  svg {
                    class: "size-4 shrink-0", view_box: "0 0 16 16", "aria-hidden": "true",
                    fill: if saved()[index] { "currentColor" } else { "none" },
                    stroke: "currentColor", stroke_width: "1.5", stroke_linejoin: "round",
                    path { d: "M3 2h10v12l-5-3-5 3Z" }
                  }
                  if zh { "收藏" } else { "Save" }
                }
              }
            }
          }
        }
      }
      p { role: "status", class: "mt-3 text-sm tabular-nums",
        if zh { "本页收藏 {count} / 4" } else { "Saved on this page {count} / 4" }
      }
    }
  }
}

fn landscape(index: usize) -> Element {
  rsx! {
    svg {
      class: match index {
        0 => "h-[min(9rem,60cqi)] w-full",
        1 => "h-[min(8rem,55cqi)] w-full rounded-md",
        _ => "absolute inset-0 h-full w-full",
      },
      view_box: "0 0 400 180", preserve_aspect_ratio: "xMidYMid slice", "aria-hidden": "true",
      match index {
        0 => rsx! {
          rect { width: "400", height: "180", fill: "#ffaa76" }
          circle { cx: "246", cy: "77", r: "37", fill: "#fff1bc" }
          path { d: "M0 103h400v77H0z", fill: "#146459" }
          path { d: "M210 108h70l-54 5h38l-25 4 22 4-36 4h46l-24 4", fill: "#fff1bc" }
          path { d: "M0 73 67 87 94 80 172 99 207 132 175 127 146 153 110 161 95 180H0Z", fill: "#142e43" }
          path { d: "M142 94 147 48h12l5 53Z", fill: "#fff1bc" }
          path { d: "M146 58h14l2 11h-17z", fill: "#dc543c" }
          path { d: "M143 49h20m-16 0V38h12v11m-16-11 10-8 10 8", stroke: "#142e43", stroke_width: "3", fill: "none" }
          path { d: "M0 180 104 126 154 151 231 180", fill: "#146459" }
        },
        1 => rsx! {
          rect { width: "400", height: "180", fill: "#84bae4" }
          circle { cx: "153", cy: "62", r: "34", fill: "#fff1bc" }
          path { d: "M0 130 113 65 159 93 214 26 271 87 299 63 400 132V180H0Z", fill: "#fff" }
          path { d: "M0 130 113 65 94 99 113 91 142 100 214 26 190 85 210 75 219 92 240 71 271 87 299 63 283 104 312 91 400 132V180H0Z", fill: "#437899" }
          path { d: "M0 99 99 130 179 118 248 134 400 92V180H0Z", fill: "#146459" }
          path { d: "M0 151 71 137 179 171 289 132 400 153V180H0Z", fill: "#142e43" }
          for (x, y) in [(104, 91), (124, 112), (272, 84), (298, 102), (316, 74)] {
            path { transform: "translate({x} {y})", d: "M0 0 11 32 6 30 18 64H-18L-6 30-11 32Z", fill: "#142e43" }
          }
        },
        2 => rsx! {
          rect { width: "400", height: "180", fill: "#a1ddd1" }
          path { d: "M0 0H107Q146 67 196 78L226 107H0ZM400 0H317L291 44 241 77 210 107H400Z", fill: "#146459" }
          path { d: "M0 25 87 44 140 93 186 109H0ZM400 4 293 79 261 83 231 109H400Z", fill: "#142e43" }
          path { d: "M0 107H400V180H0Z", fill: "#499995" }
          path { d: "M0 107H179L92 120 168 127 57 146 0 172ZM400 107H236L320 117 254 131 400 164Z", fill: "#146459" }
          path { d: "M203 70 181 118H203ZM206 85V118H220Z", fill: "#fff1bc" }
          path { d: "M178 121H224L214 128H184Z", fill: "#142e43" }
          path { d: "M187 133H220L198 137 211 143 191 148 206 154", fill: "#a1ddd1" }
        },
        _ => rsx! {
          rect { width: "400", height: "180", fill: "#142e43" }
          circle { cx: "250", cy: "72", r: "54", fill: "#fff1bc" }
          path { d: "M0 141Q98 69 217 105T400 56V180H0Z", fill: "#84bae4" }
          path { d: "M0 138Q123 92 206 130T400 100V180H0Z", fill: "#fff1bc" }
          path { d: "M0 110Q98 98 175 154T400 118V180H0Z", fill: "#146459" }
        },
      }
    }
  }
}
