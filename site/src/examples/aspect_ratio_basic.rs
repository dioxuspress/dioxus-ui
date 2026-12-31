use dioxus::prelude::*;
use dioxus_shadcn::AspectRatio;

#[component]
pub fn AspectRatioBasicDemo(#[props(default)] zh: bool) -> Element {
  let crops = if zh {
    [("全景", "条纹灯塔旁升起的太阳"), ("居中裁切", "岩石岬角上的条纹灯塔")]
  } else {
    [
      ("Full view", "Sun rising beside a striped lighthouse"),
      ("Center crop", "Striped lighthouse on a rocky cape"),
    ]
  };

  rsx! {
    div { class: "@container mx-auto w-full max-w-2xl", lang: if zh { "zh" } else { "en" },
      // Matching the column widths to the ratios keeps the horizon level.
      div { class: "grid grid-cols-1 gap-4 @[28rem]:grid-cols-[16fr_9fr]",
        for ((ratio, label), (caption, alt)) in [(16.0 / 9.0, "16:9"), (1.0, "1:1")].into_iter().zip(crops) {
          figure { class: "min-w-0",
            AspectRatio { ratio, class: "rounded-lg bg-muted",
              img { class: "block size-full object-cover", src: COAST, alt }
            }
            figcaption { class: "mt-2 text-sm text-foreground wrap-anywhere",
              strong { class: "me-1 font-semibold tabular-nums", dir: "ltr", "{label}" }
              " {caption}"
            }
          }
        }
      }
    }
  }
}

// Replace this landscape with your own 16:9 image URL.
const COAST: &str = r#"data:image/svg+xml,<svg xmlns='http://www.w3.org/2000/svg' width='480' height='270' viewBox='0 0 480 270'>
  <rect width='480' height='270' fill='%23ffbf91'/>
  <circle cx='62' cy='98' r='34' fill='%23fff2b2'/>
  <path fill='%23ffdfae' d='M0 51h85l-17 4H0zm102 19h72l-12 3H90zm212 25h166v-7H350z'/>
  <path fill='%23d48379' d='M0 108l45 21 49 6 49-16 32 6 18 12 92-9 77-28 23 3 56-35 39-4v105H0Z'/>
  <path fill='%23426470' d='M0 129l88 15 52-8 80 14 62-4 83-18 14 3 101-36v73H0Z'/>
  <path fill='%232c8990' d='M0 154h480v116H0Z'/>
  <path stroke='%23ffd69f' stroke-width='4' d='M18 157h78M29 166h50m-39 11h54M17 190h51m-29 17h38m-24 20h20'/>
  <path fill='%23fff1cd' d='M214 184l12-112h20l12 112zm48-48h47v60h-47z'/>
  <path fill='%23e34d32' d='M223 99h26l2 21h-30zm-5 44h36l2 21h-40zm40-4 13-18h28l15 18z'/>
  <path fill='%23133046' d='M234 28h4v10l15 12v5h-34v-5l15-12zm-12 27h28v16h8v6h-44v-6h8zm10 33h8v9h-8zm0 39h8v10h-8zm39 21h9v11h-9zm18 0h9v27h-9z'/>
  <path fill='%23ffdb73' d='M227 55h18v16h-18z'/>
  <path fill='%23194152' d='M480 157l-44-7-61 26-32-9-26 7-71-7-58 10-25 25-37 9-23 26H0v33h480Z'/>
  <path fill='%230d293e' d='M0 261l131-19 50-27 50-3 41-27 43 6 32 12 87-34 46 22v79H0Z'/>
  <path fill='none' stroke='%23133046' stroke-width='3' d='M141 85q8-2 14 5 2-9 11-11m-47 17q6 0 10 5 3-6 10-7m197-33q12-2 18 5 5-10 17-12'/>
</svg>"#;
