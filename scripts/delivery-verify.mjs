#!/usr/bin/env node
import assert from "node:assert/strict";
import { execFileSync } from "node:child_process";
import { copyFileSync, existsSync, mkdirSync, mkdtempSync, readFileSync, readdirSync, rmSync, writeFileSync } from "node:fs";
import { homedir, tmpdir } from "node:os";
import { join, resolve } from "node:path";
import { parseArgs } from "node:util";
import { gzipSync } from "node:zlib";
import { compile } from "@tailwindcss/node";
import { Scanner } from "@tailwindcss/oxide";
import { buildSync, version as esbuildVersion } from "esbuild";
import { transform } from "lightningcss";

const { values: { cold } } = parseArgs({ options: { cold: { type: "boolean" } } });
const target = "wasm32-unknown-unknown";
const styled = resolve("crates/dioxus-shadcn");
const cargo = (args, options) => execFileSync("cargo", [...args, "--offline"], {
  encoding: "utf8", maxBuffer: 8 * 1024 * 1024, ...options,
});
const metadata = JSON.parse(cargo(["metadata", "--locked", "--no-deps", "--format-version=1"]));
const library = metadata.packages.find(({ name }) => name === "dioxus-shadcn");
assert.deepEqual(library.features.default, []);
const features = Object.keys(library.features).filter((name) => name !== "default");
const version = /name = "wasm-bindgen"\r?\nversion = "(.+?)"/.exec(readFileSync("Cargo.lock", "utf8"))[1];
const cached = join(homedir(), ".dx", "tools", `wasm-bindgen-${version}`, "wasm-bindgen");
const bindgen = process.env.WASM_BINDGEN || (existsSync(cached) ? cached : "wasm-bindgen");
const toolVersion = (command) => execFileSync(command, ["--version"], { encoding: "utf8" }).trim();
assert.equal(toolVersion(bindgen), `wasm-bindgen ${version}`, "Set WASM_BINDGEN to the CLI matching Cargo.lock");
console.log(library.name, library.version, features.length, "features", toolVersion("rustc"),
  toolVersion(bindgen), toolVersion("wasm-opt"), "esbuild", esbuildVersion, process.version);

const cli = cargo(["build", "--locked", "-p", "dioxus-shadcn-cli", "--message-format=json"])
  .trim().split("\n").map(JSON.parse).find((item) => item.target?.name === "dxui" && item.executable).executable;
const native = 'button { "Save" }';
const button = 'Button { "Save" }';
const dialog = button + ' Dialog { DialogTrigger { "Open" } DialogOverlay {} DialogContent { DialogTitle { "Title" } DialogClose { "Close" } } }';
const click = (body) => body.replace("{", "{ onclick: move |_| {},");
const cases = [
  ["native", [], native],
  ["unused", ["button"], native],
  ["nativeClick", [], click(native)],
  ["button", ["button"], button],
  ["buttonClick", ["button"], click(button)],
  ["unusedDialog", ["button", "dialog"], button],
  ["all", features, button],
  ["copy", [], button],
  ["swap", ["button", "swap"], button + ' Swap { active: false, on: rsx! { "On" }, off: rsx! { "Off" } }'],
  ["dialog", ["button", "dialog"], dialog],
  ["allDialog", features, dialog],
  ["copyDialog", [], dialog],
];

function bytes(data) {
  return { raw: data.length, gzip: gzipSync(data, { level: 9 }).length };
}

async function measureCss(app, withDialog) {
  const input = readFileSync(join(app, "assets/dioxus-shadcn.css"), "utf8")
    .replace('@import "tailwindcss";', '@import "tailwindcss" source(none);');
  const src = join(styled, "src");
  const buttonFile = join(src, "button.rs");
  const scoped = [buttonFile, join(src, "density.rs")];
  const paths = {
    tokens: [], broad: [src], button: scoped,
    copy: [join(app, "src/components/ui")], copyDialog: [join(withDialog, "src/components/ui")],
    swap: [...scoped, join(src, "swap.rs")], dialog: [...scoped, join(src, "dialog.rs")],
    missingDensity: [buttonFile],
  };
  const sizes = {};
  for (const [name, files] of Object.entries(paths)) {
    const directives = files.map((file) => `@source "${file.replaceAll("\\", "/")}";`);
    const compiler = await compile([input, ...directives].join("\n"), { base: process.cwd(), onDependency() {} });
    assert.equal(compiler.root, "none");
    const css = compiler.build(files.length ? new Scanner({ sources: compiler.sources }).scan() : []);
    const checkButton = () => {
      for (const selector of [".bg-primary", ".animate-spin", ".min-h-11"]) {
        assert.ok(css.includes(`${selector} {`), `${name} missing ${selector}`);
      }
    };
    if (name === "missingDensity") {
      assert.throws(checkButton, /missing \.min-h-11/);
      continue;
    }
    if (files.length) checkButton();
    else assert.ok(!css.includes(".bg-primary {"));
    if (name === "copy" || name === "copyDialog") {
      assert.equal(css.includes(".overscroll-contain {"), name === "copyDialog", name);
    }
    sizes[name] = bytes(transform({ filename: "input.css", code: Buffer.from(css), minify: true }).code);
  }
  console.log("CSS bytes", sizes);
  assert.ok(sizes.tokens.gzip < sizes.button.gzip && sizes.button.gzip < sizes.broad.gzip);
  assert.ok(sizes.copy.gzip < sizes.copyDialog.gzip && sizes.copyDialog.gzip < sizes.broad.gzip);
}

function build(app, cache) {
  const start = performance.now();
  const output = cargo(["build", "--quiet", "--release", "--target", target, "--target-dir", cache, "--message-format=json-render-diagnostics"], { cwd: app });
  const ms = Math.round(performance.now() - start);
  const artifact = output.trim().split("\n").map(JSON.parse).find((item) => item.target?.name === "dxsize" && item.executable);
  assert.equal(artifact.fresh, false, "A cached binary cannot count as a repeat link");
  const out = join(app, "out");
  execFileSync(bindgen, ["--target", "web", "--no-typescript", "--out-dir", out, artifact.executable]);
  const wasm = join(out, "dxsize_bg.wasm");
  execFileSync("wasm-opt", ["-Oz", "--enable-bulk-memory", "--enable-nontrapping-float-to-int",
    "--enable-sign-ext", "--enable-mutable-globals", wasm, "-o", wasm]);
  // Binding snippets can be emitted for unused features. Follow the actual imports.
  const bundle = buildSync({
    entryPoints: [join(out, "dxsize.js")], format: "esm", bundle: true, minify: true, write: false,
  });
  return { ms, wasm: bytes(readFileSync(wasm)), js: bytes(bundle.outputFiles[0].contents) };
}

function verify(results) {
  const code = (sample) => sample.wasm.gzip + sample.js.gzip;
  const noise = Math.max(...Object.values(results).map(([a, b]) => Math.abs(code(a) - code(b))));
  const delta = (name, base = "button") => results[name].map((sample, i) => code(sample) - code(results[base][i]));
  const rendered = Math.min(...delta("swap"), ...delta("dialog"));
  console.log("Paired gzip deltas (bytes)", {
    noise, unused: delta("unused", "native"), unusedDialog: delta("unusedDialog"), all: delta("all"),
    clickable: delta("buttonClick", "nativeClick"), copy: delta("copy"), swap: delta("swap"), dialog: delta("dialog"),
    allDialog: delta("allDialog", "all"), copyDialog: delta("copyDialog", "copy"),
  });
  assert.ok(rendered > noise, "Repeat noise obscures rendered components");
  const limit = (noise + rendered) / 2;
  const checkUnused = (name, base) => {
    for (const diff of delta(name, base)) assert.ok(Math.abs(diff) <= limit, `${name} retained ${diff} bytes (limit ${limit})`);
  };
  checkUnused("unused", "native");
  checkUnused("unusedDialog");
  checkUnused("all");
  checkUnused("allDialog", "dialog");
  for (const base of ["all", "copy"]) {
    const name = base + "Dialog";
    assert.ok(delta(name, base).every((diff) => diff > noise), `${name} missing a measurable Dialog`);
  }
  assert.throws(() => checkUnused("swap"), /swap retained/);
  assert.throws(() => checkUnused("dialog"), /dialog retained/);
}

const dir = mkdtempSync(join(tmpdir(), "dxui-delivery-"));
try {
  const results = {};
  for (const [name, enabled, body] of cases) {
    const app = join(dir, name);
    const cache = join(cold ? app : dir, "target");
    const copy = name === "copy" || name === "copyDialog";
    mkdirSync(join(app, "src"), { recursive: true });
    copyFileSync("Cargo.lock", join(app, "Cargo.lock"));
    let imports = "";
    let dependency = "";
    if (enabled.length) {
      dependency = `dioxus-shadcn = { path = ${JSON.stringify(styled)}, default-features = false, features = ${JSON.stringify(enabled)} }`;
      if (body.includes("Button")) imports = "use dioxus_shadcn::*;";
    } else if (copy) {
      imports = "mod components { pub mod ui; }\nuse components::ui::button::Button;";
      if (name === "copyDialog") {
        imports += "\nuse components::ui::dialog::*;";
        dependency = `serde = "1"

[target.'cfg(target_arch = "wasm32")'.dependencies]
serde_json = "1"
wasm-bindgen = "0.2"`;
      }
    }
    writeFileSync(join(app, "Cargo.toml"), `[package]
name = "dxsize"
version = "0.1.0"
edition = "2024"

[dependencies]
dioxus = { version = "0.7", features = ["web"] }
${dependency}

[profile.release]
opt-level = "z"
lto = true
codegen-units = 1
`);
    const main = join(app, "src/main.rs");
    const source = `use dioxus::prelude::*;\n${imports}\nfn main() { dioxus::launch(app); }\nfn app() -> Element { rsx! { ${body} } }\n`;
    writeFileSync(main, source);
    if (copy) {
      execFileSync(cli, ["init"], { cwd: app });
      execFileSync(cli, ["add", "button"], { cwd: app });
      const ui = join(app, "src/components/ui");
      if (name === "copyDialog") {
        execFileSync(cli, ["add", "dialog"], { cwd: app });
        const previous = join(dir, "copy/src/components/ui");
        for (const file of readdirSync(previous)) {
          if (file === "mod.rs") continue;
          assert.deepEqual(readFileSync(join(ui, file)), readFileSync(join(previous, file)), file);
        }
      }
      const files = Object.fromEntries(readdirSync(ui).map((file) => [file, readFileSync(join(ui, file)).length]));
      console.log(name, "UI bytes", files, "total", Object.values(files).reduce((a, b) => a + b));
    }
    const first = build(app, cache);
    writeFileSync(main, source);
    const repeat = build(app, cache);
    results[name] = [first, repeat];
    console.log(name, cold || name === "native" ? "cold" : "shared", first, "warm", repeat);
    if (cold) rmSync(cache, { recursive: true });
  }
  await measureCss(join(dir, "copy"), join(dir, "copyDialog"));
  verify(results);
} finally {
  rmSync(dir, { recursive: true, force: true });
}
