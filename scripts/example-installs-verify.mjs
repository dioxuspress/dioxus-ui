#!/usr/bin/env node
// Each Cargo invocation has one example and exactly its declared features.
// Sharing a target cache is safe. A single workspace build would unify features.
import { spawnSync } from "node:child_process";
import assert from "node:assert/strict";
import { copyFileSync, mkdirSync, mkdtempSync, readFileSync, rmSync, writeFileSync } from "node:fs";
import { tmpdir } from "node:os";
import { join } from "node:path";
import { siteExamples } from "./docs-catalog-builder.mjs";

const all = siteExamples();
const selected = new Set(process.argv.slice(2));
const clipboard = selected.delete("--clipboard");
for (const name of selected) {
  if (!all.some((example) => example.module === name)) throw new Error(`Unknown example: ${name}`);
}
const examples = all.filter(({ module, slug }) =>
  selected.size ? selected.has(module) : !clipboard || ["dialog", "data-table"].includes(slug),
);
const version = /^version = "(\d+\.\d+)\.\d+"/m.exec(readFileSync("Cargo.toml", "utf8"))[1];

async function copiedExamples() {
  const { launchBrowser, serveDioxusWebWithStrictCsp, watchCspViolations } = await import("./browser-check-support.mjs");
  const { expect } = await import("@playwright/test");
  const server = serveDioxusWebWithStrictCsp({ packageName: "dioxus-ui-site", port: 45251 });
  const browser = await launchBrowser("scripts/example-installs-verify.mjs");
  const copied = new Map();
  try {
    await server.ready();
    const page = await browser.newPage({ permissions: ["clipboard-read", "clipboard-write"] });
    const csp = await watchCspViolations(page);
    const copy = async (button, code) => {
      const text = await code.textContent();
      await page.evaluate(() => navigator.clipboard.writeText("pending"));
      await button.click();
      await expect.poll(() => page.evaluate(() => navigator.clipboard.readText())).toBe(text);
      return text;
    };
    for (const lang of ["en", "zh"]) {
      for (const slug of new Set(examples.map((example) => example.slug))) {
        await page.goto(`${server.url}/components/${slug}?lang=${lang}`);
        await page.locator(`[data-site-lang="${lang}"] main [data-component="${slug}"]`).waitFor();
        const bare = page.locator("main pre code.language-toml").first();
        await expect(bare).toContainText(`features = ["${slug}"]`);
        for (const { module, features } of examples.filter((example) => example.slug === slug)) {
          const card = page.locator(`[data-example-module="${module}"]`);
          const setup = card.locator("[data-example-cargo]");
          await expect(setup.locator("summary")).toBeVisible();
          await setup.locator("summary").click();
          const manifest = await copy(setup.locator("[data-site-copy]"), setup.locator("pre code"));
          assert.ok(manifest.includes(`version = "${version}"`), module);
          assert.deepEqual(JSON.parse(/^features = (.+)$/m.exec(manifest)[1]), features, module);
          await card.getByRole("tab", { name: lang === "zh" ? "代码" : "Code", exact: true }).first().click();
          const source = card.locator("[data-site-example-source]");
          const body = await copy(source.locator("..").locator("[data-site-copy]"), source);
          assert.equal(body, readFileSync(`site/src/examples/${module}.rs`, "utf8"), module);
          if (lang === "zh") assert.deepEqual({ manifest, body }, copied.get(module), module);
          copied.set(module, { manifest, body });
        }
        assert.deepEqual(await csp.violations(), []);
      }
    }
    return copied;
  } finally {
    await browser.close();
    await server.stop();
  }
}

const copied = clipboard ? await copiedExamples() : null;
const root = mkdtempSync(join(tmpdir(), "dxui-example-installs-"));
const crate = join(process.cwd(), "crates/dioxus-shadcn");
const failures = [];
try {
  for (const { module, demo, features } of examples) {
    const cwd = join(root, module);
    mkdirSync(cwd);
    copyFileSync("Cargo.lock", join(cwd, "Cargo.lock"));
    const recipe = copied?.get(module);
    const path = `path = ${JSON.stringify(crate)}`;
    const dependencies = recipe
      ? recipe.manifest.replace(`version = "${version}"`, path)
      : `[dependencies]
dioxus = "0.7"
dioxus-shadcn = { ${path}, default-features = false, features = ${JSON.stringify(features)} }`;
    writeFileSync(join(cwd, "Cargo.toml"), `[package]
name = "dxui-${module.replaceAll("_", "-")}"
version = "0.0.0"
edition = "2024"

[workspace]

[lib]
path = "lib.rs"

${dependencies}
`);
    const source = recipe?.body ?? readFileSync(`site/src/examples/${module}.rs`, "utf8");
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
  console.log(`Isolated crate installs passed (${examples.length}/${all.length} examples${clipboard ? ", EN/ZH clipboard, strict CSP" : ""})`);
} finally {
  rmSync(root, { recursive: true, force: true });
}
