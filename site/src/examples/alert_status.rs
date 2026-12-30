use dioxus::prelude::*;
use dioxus_shadcn::{Alert, AlertDescription, AlertTitle, AlertVariant};

#[component]
pub fn AlertStatusDemo(#[props(default)] zh: bool) -> Element {
  rsx! {
    div {
      lang: if zh { "zh" } else { "en" },
      class: "@container grid max-w-lg gap-4 text-balance wrap-anywhere @max-[14rem]:[&>[role=alert]]:px-2",
      Alert { variant: AlertVariant::Success,
        AlertTitle { class: "leading-tight", if zh { "款项已收到" } else { "Payment received" } }
        AlertDescription { variant: AlertVariant::Success,
          if zh { "发票 INV-001 的款项已付清。" } else { "Invoice INV-001 is paid in full." }
        }
      }
      Alert { variant: AlertVariant::Warning,
        AlertTitle { class: "leading-tight", if zh { "存储空间即将用尽" } else { "Storage almost full" } }
        AlertDescription { variant: AlertVariant::Warning,
          if zh { "10 GB 存储空间已用 90%。" } else { "You’ve used 90% of your 10 GB plan." }
        }
      }
      Alert { variant: AlertVariant::Info,
        AlertTitle { class: "leading-tight", if zh { "计划维护" } else { "Service update" } }
        AlertDescription { variant: AlertVariant::Info,
          if zh { "周日 02:00 至 03:00（UTC）仅可读取数据。" }
          else { "Read-only on Sunday from 02:00 to 03:00 UTC." }
        }
      }
    }
  }
}
