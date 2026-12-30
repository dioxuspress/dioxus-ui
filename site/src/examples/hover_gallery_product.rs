use dioxus::prelude::*;
use dioxus_shadcn::{HoverGallery, HoverGalleryImage};

#[component]
pub fn HoverGalleryProductDemo(#[props(default)] zh: bool) -> Element {
  // Published 0.11.0 hides inactive images with opacity alone and suppresses focus.
  let legacy = "[&_img.opacity-0]:invisible [&:has(.opacity-0)_button:focus-visible]:[outline:2px_solid_var(--foreground)] [&_button:focus-visible]:-outline-offset-3 motion-reduce:[&_:is(img,span)]:transition-none in-[[data-dxui-motion=off]]:[&_:is(img,span)]:transition-none";
  rsx! {
    figure { lang: if zh { "zh" } else { "en" }, class: "mx-auto grid w-full max-w-md gap-3 {legacy}",
      HoverGallery {
        class: "aspect-4/3 w-full border border-border",
        images: vec![
          camera(FRONT, if zh { "相机正面和镜头" } else { "Camera front and lens" }),
          camera(TOP, if zh { "相机顶部和快门按钮" } else { "Camera top and shutter button" }),
          camera(BACK, if zh { "相机背面和取景屏" } else { "Camera back and display" }),
        ],
      }
      figcaption { class: "text-center text-sm text-balance text-foreground wrap-anywhere",
        if zh {
          "悬停预览，轻触或按 Tab 键选择角度。"
        } else {
          "Hover to preview. Tap or press Tab to select a view."
        }
      }
    }
  }
}

// Replace these drawings with product URLs when using your own photos.
fn camera(view: &str, alt: &str) -> HoverGalleryImage {
  let svg = format!(
    r#"<svg xmlns='http://www.w3.org/2000/svg' viewBox='0 0 320 240' fill='#112e38'>
      <rect width='320' height='240' fill='#c4e5df'/>
      <path d='M0 178 320 96V240H0Z' fill='#9fd2ca'/>
      <ellipse cx='164' cy='194' rx='113' ry='9' opacity='.16'/>
      {view}
    </svg>"#
  );
  HoverGalleryImage::new(format!("data:image/svg+xml,{}", svg.replace('#', "%23")), alt)
}

const FRONT: &str = r#"
  <rect x='66' y='52' width='29' height='13' rx='5' fill='#f65d32'/>
  <rect x='53' y='60' width='214' height='130' rx='16'/>
  <rect x='53' y='58' width='214' height='123' rx='16' fill='#fff6db'/>
  <path d='M53 98H267V170H53Z' fill='#21616a'/>
  <rect x='68' y='71' width='38' height='16' rx='5'/>
  <path d='M74 79H100' stroke='#ffd578' stroke-width='8' stroke-dasharray='3 2'/>
  <circle cx='241' cy='79' r='7' fill='#f65d32'/>
  <circle cx='171' cy='125' r='52' fill='#112e38' opacity='.4'/>
  <circle cx='168' cy='120' r='49' stroke='#fff6db' stroke-width='5'/>
  <circle cx='168' cy='120' r='41' stroke='#86b3ae' stroke-dasharray='1 3' stroke-width='5'/>
  <circle cx='168' cy='120' r='31' fill='#21616a'/>
  <circle cx='168' cy='120' r='21'/>
  <circle cx='155' cy='108' r='9' fill='#fff6db'/>
  <circle cx='181' cy='131' r='4' fill='#73dbcc'/>"#;

const TOP: &str = r#"
  <rect x='111' y='112' width='98' height='68' rx='6'/>
  <path d='M111 142H209M111 168H209' stroke='#86b3ae' stroke-width='8'/>
  <path d='M115 155H205' stroke='#418589' stroke-width='12' stroke-dasharray='2 3'/>
  <rect x='53' y='62' width='214' height='72' rx='16' fill='#21616a'/>
  <rect x='53' y='56' width='214' height='68' rx='16' fill='#fff6db'/>
  <circle cx='84' cy='90' r='21'/>
  <circle cx='84' cy='90' r='14' fill='#f65d32'/>
  <path d='M139 78H181V102H139Z' fill='#86b3ae'/>
  <path d='M143 78V102M177 78V102' stroke='#112e38' stroke-width='5'/>
  <circle cx='229' cy='90' r='25'/>
  <circle cx='229' cy='90' r='19' stroke='#9fd2ca' stroke-dasharray='2 4' stroke-width='4'/>
  <path d='M229 90 240 79' stroke='#fff6db' stroke-width='4'/>"#;

const BACK: &str = r#"
  <rect x='225' y='52' width='29' height='13' rx='5' fill='#f65d32'/>
  <rect x='53' y='60' width='214' height='130' rx='16'/>
  <rect x='53' y='58' width='214' height='123' rx='16' fill='#fff6db'/>
  <rect x='53' y='92' width='214' height='79' fill='#21616a'/>
  <rect x='64' y='70' width='149' height='100' rx='8'/>
  <path d='M73 79H204V161H73Z' fill='#ffd58b'/>
  <circle cx='162' cy='106' r='19' fill='#f65d32'/>
  <path d='M73 129 116 94 150 130 184 114 204 133V161H73Z' fill='#418589'/>
  <path d='M73 119 144 148 204 123V161H73Z'/>
  <circle cx='239' cy='85' r='8'/>
  <circle cx='239' cy='128' r='16' stroke='#9fd2ca' stroke-width='3'/>
  <circle cx='239' cy='128' r='6' fill='#fff6db'/>"#;
