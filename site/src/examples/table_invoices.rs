use dioxus::prelude::*;
use dioxus_shadcn::{
  Table, TableBody, TableCaption, TableCell, TableFooter, TableHead, TableHeader, TableRow,
};

#[component]
pub fn TableInvoicesDemo(#[props(default)] zh: bool) -> Element {
  let invoices = [
    (
      "INV001",
      if zh { "已付款" } else { "Paid" },
      if zh { "信用卡" } else { "Credit card" },
      "$250.00",
    ),
    ("INV002", if zh { "待处理" } else { "Pending" }, "PayPal", "$150.00"),
    (
      "INV003",
      if zh { "未付款" } else { "Unpaid" },
      if zh { "银行转账" } else { "Bank transfer" },
      "$350.00",
    ),
  ];

  rsx! {
    Table { class: "max-sm:[&_:is(th,td)]:px-1",
      TableCaption { if zh { "最近的发票" } else { "A list of your recent invoices." } }
      TableHeader {
        TableRow {
          TableHead { if zh { "发票编号" } else { "Invoice" } }
          TableHead { if zh { "状态" } else { "Status" } }
          TableHead { if zh { "付款方式" } else { "Method" } }
          TableHead { class: "text-right", if zh { "金额" } else { "Amount" } }
        }
      }
      TableBody {
        for (invoice, status, method, amount) in invoices {
          TableRow { key: "{invoice}",
            TableCell { class: "font-medium", "{invoice}" }
            TableCell { "{status}" }
            TableCell { "{method}" }
            TableCell { class: "text-right", "{amount}" }
          }
        }
      }
      TableFooter {
        TableRow {
          TableCell { if zh { "合计" } else { "Total" } }
          TableCell {}
          TableCell {}
          TableCell { class: "text-right", "$750.00" }
        }
      }
    }
  }
}
