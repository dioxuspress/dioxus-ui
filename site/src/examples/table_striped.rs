use dioxus::prelude::*;
use dioxus_shadcn::{Table, TableBody, TableCaption, TableCell, TableHead, TableHeader, TableRow};

const METRICS: [(&str, &str, &str, &str); 4] = [
  ("us-east-1", "99.98%", "24 ms", "412 req/s"),
  ("eu-central-1", "99.95%", "31 ms", "289 req/s"),
  ("ap-northeast-1", "99.99%", "19 ms", "356 req/s"),
  ("ap-southeast-1", "99.92%", "42 ms", "198 req/s"),
];

#[component]
pub fn TableStripedDemo(#[props(default)] zh: bool) -> Element {
  let title = if zh { "区域性能指标" } else { "Regional performance" };

  rsx! {
    div {
      class: "m-1 grid min-w-0 grid-cols-[minmax(max-content,1fr)] overflow-x-auto rounded-md border border-border focus-visible:outline-2 focus-visible:outline-[color:var(--dxui-focus,var(--foreground))]",
      role: "region",
      "aria-label": title,
      tabindex: "0",
      Table { striped: true, compact: true, sticky_header: true,
        class: "whitespace-nowrap max-sm:[&_:is(th,td)]:px-2",
        TableCaption { class: "sr-only", "{title}" }
        TableHeader { class: "bg-muted/50",
          TableRow {
            TableHead { if zh { "区域" } else { "Region" } }
            TableHead { if zh { "可用率" } else { "Uptime" } }
            TableHead { class: "text-right", if zh { "P95 延迟" } else { "P95 Latency" } }
            TableHead { class: "text-right", if zh { "吞吐量" } else { "Throughput" } }
          }
        }
        TableBody {
          for (region, uptime, latency, rps) in METRICS {
            TableRow { key: "{region}",
              TableCell { class: "font-mono font-medium", "{region}" }
              TableCell { "{uptime}" }
              TableCell { class: "text-right tabular-nums", "{latency}" }
              TableCell { class: "text-right tabular-nums", "{rps}" }
            }
          }
        }
      }
    }
  }
}
