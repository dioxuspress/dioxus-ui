use dioxus::prelude::*;
use dioxus_shadcn::{Avatar, AvatarFallback, AvatarGroup};

#[component]
pub fn AvatarGroupDemo(#[props(default)] zh: bool) -> Element {
  let people = if zh { ["陈", "林", "吴"] } else { ["M", "L", "K"] };
  let names = if zh { ["陈米拉", "林雨", "吴凯"] } else { ["Mira", "Lin", "Kai"] };
  let status = if zh { ["在线", "离开", "离线"] } else { ["Online", "Away", "Offline"] };

  rsx! {
    div { class: "flex flex-wrap items-center justify-center gap-6 wrap-anywhere",
      lang: if zh { "zh" } else { "en" },
      div { class: "grid justify-items-center gap-3",
        div {
          role: "img",
          "aria-label": if zh { "陈米拉、林雨、吴凯，另有 4 人" } else { "Mira, Lin, Kai and 4 more" },
          AvatarGroup { class: "-space-x-1",
            for (initial, tone) in [
              (people[0], "bg-primary text-primary-foreground"),
              (people[1], "bg-secondary text-secondary-foreground"),
              (people[2], "bg-accent text-accent-foreground"),
              ("+4", "bg-muted text-foreground"),
            ] {
              Avatar { key: "{initial}", class: "size-7",
                AvatarFallback { class: "{tone} text-xs", bdi { dir: "ltr", "{initial}" } }
              }
            }
          }
        }
        p { class: "text-xs text-muted-foreground", if zh { "7 位成员" } else { "7 members" } }
      }
      ul { class: "flex flex-wrap justify-center gap-4",
        for (i, color) in ["bg-success", "bg-warning", "bg-muted-foreground"].into_iter().enumerate() {
          li { key: "{i}", class: "grid justify-items-center gap-2 text-xs",
            div { class: "relative", "aria-hidden": "true",
              Avatar { AvatarFallback { {people[i]} } }
              span { class: "absolute end-0 bottom-0 size-3 rounded-full border-2 border-background {color}" }
            }
            p { class: "sr-only", {names[i]} }
            span { {status[i]} }
          }
        }
      }
    }
  }
}
