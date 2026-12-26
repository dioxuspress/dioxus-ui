#!/usr/bin/env node
// Each Cargo invocation has one example and exactly its declared features.
// Sharing a target cache is safe. A single workspace build would unify features.
import { spawnSync } from "node:child_process";
import { copyFileSync, mkdirSync, mkdtempSync, readFileSync, rmSync, writeFileSync } from "node:fs";
import { tmpdir } from "node:os";
import { join } from "node:path";
import { siteExamples } from "./docs-catalog-builder.mjs";

const all = siteExamples();
const selected = new Set(process.argv.slice(2));
for (const name of selected) {
  if (!all.some((example) => example.module === name)) throw new Error(`Unknown example: ${name}`);
}
const examples = all.filter(({ module }) => !selected.size || selected.has(module));
const root = mkdtempSync(join(tmpdir(), "dxui-example-installs-"));
const crate = join(process.cwd(), "crates/dioxus-shadcn");
const failures = [];
try {
  for (const { module, demo, features } of examples) {
    const cwd = join(root, module);
    mkdirSync(cwd);
    copyFileSync("Cargo.lock", join(cwd, "Cargo.lock"));
    writeFileSync(join(cwd, "Cargo.toml"), `[package]
name = "dxui-${module.replaceAll("_", "-")}"
version = "0.0.0"
edition = "2024"

[workspace]

[lib]
path = "lib.rs"

[dependencies]
dioxus = "0.7"
dioxus-shadcn = { path = ${JSON.stringify(crate)}, default-features = false, features = ${JSON.stringify(features)} }
`);
    const source = readFileSync(`site/src/examples/${module}.rs`, "utf8");
    writeFileSync(join(cwd, "lib.rs"), `${source}\nconst _: fn() -> dioxus::prelude::Element = ${demo};\n`);
    const result = spawnSync("cargo", ["check", "--quiet", "--offline", "--color", "never"], {
      cwd,
      env: { ...process.env, CARGO_INCREMENTAL: "0", CARGO_TARGET_DIR: process.env.CARGO_TARGET_DIR || join(root, "target") },
      encoding: "utf8",
    });
    if (result.error) throw result.error;
    if (result.status !== 0) {
      console.error(`[crate] ${module} (${features.join(", ")})\n${result.stderr}`);
      failures.push(module);
      if (!result.stderr.includes("error[")) break;
    }
  }
  if (failures.length) throw new Error(`Isolated crate installs failed: ${failures.join(", ")}`);
  console.log(`Isolated crate installs passed (${examples.length}/${all.length} examples)`);
} finally {
  rmSync(root, { recursive: true, force: true });
}
