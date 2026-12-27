#!/usr/bin/env node
import { mkdirSync, readdirSync, readFileSync, writeFileSync } from "node:fs";
import { join, resolve } from "node:path";
import { fileURLToPath } from "node:url";
import { buildDocsCatalog } from "./docs-catalog-builder.mjs";

const escapeHtml = (text) => text.replaceAll("&", "&amp;").replaceAll("<", "&lt;")
  .replaceAll(">", "&gt;").replaceAll('"', "&quot;").replaceAll("'", "&#39;");

// Reuse the prefix dx compiled into the router and its hashed module URL.
export function siteEntry(html) {
  const match = html.match(/<script\b[^>]*\bsrc="((?:\/[\w.-]+)*)\/assets\/([\w.-]+\.js)"/);
  if (!match || match[1].split("/").includes("..")) throw new Error("Expected a local dx release module");
  return { base: match[1].replace(/\/\.$/, ""), js: match[2] };
}

function pages() {
  const blocks = new URL("../crates/dioxus-shadcn-cli/blocks/", import.meta.url);
  const list = [
    ["", "dioxus-shadcn", "Accessible Rust components for Dioxus 0.7 and Tailwind CSS v4. Copy the source or enable individual Cargo features.", "components/dialog"],
    ["docs/getting-started", "Installation", "Install the CLI and set up Tailwind for copied source or a crate dependency.", "components/button"],
    ["docs/theming", "Theming", "Try 33 theme presets on an editable form. Customize density, corners and raised controls.", "components/theme-controller"],
    ["blocks", "Blocks", "Build screens with reusable Dioxus components and their dependencies.", "blocks/settings"],
    ["404.html", "Page not found", "This page does not exist. Browse the component catalog or check the address.", ""],
  ];
  for (const { slug, title, description } of buildDocsCatalog().catalog) {
    list.push(["components/" + slug, title, description, "docs/getting-started"]);
  }
  for (const file of readdirSync(blocks).filter((file) => file.endsWith(".json"))) {
    const { name, description, dependencies } = JSON.parse(readFileSync(new URL(file, blocks), "utf8"));
    list.push(["blocks/" + name, name[0].toUpperCase() + name.slice(1), description, "components/" + dependencies[0]]);
  }
  return list;
}

export function renderPage(template, { base, css, wasm }, [path, name, summary], links) {
  const title = escapeHtml(path ? name + " · dioxus-shadcn" : name);
  const description = escapeHtml(summary);
  const head = `<title>${title}</title>
    <meta name="description" content="${description}">
    <link rel="stylesheet" href="${base}/assets/${escapeHtml(css)}">
    <link rel="preload" href="${base}/assets/${escapeHtml(wasm)}" as="fetch" type="application/wasm" crossorigin>`;
  const nav = links.map(([route, label]) =>
    `<a class="underline underline-offset-4" href="${base}/${route ? escapeHtml(route) + "/" : ""}">${escapeHtml(label)}</a>`,
  ).join("\n        ");
  const boot = `<div id="site-boot-shell" class="min-h-screen bg-background text-foreground [:has([data-site-root])_&]:hidden">
      <header class="border-b border-border"><div class="mx-auto flex h-14 max-w-6xl items-center px-4 font-semibold">dioxus-shadcn</div></header>
      <main class="mx-auto max-w-6xl px-4 py-8${path ? " md:ps-72" : ""}">
        <h1 class="text-3xl font-bold">${escapeHtml(name)}</h1>
        <p class="mt-2 text-lg text-muted-foreground">${description}</p>
        <nav class="mt-6 flex flex-wrap gap-4 text-sm font-medium">${nav}</nav>
      </main>
    </div>`;
  return template.replace(/<title>[^<]*<\/title>/, () => head)
    .replace('<div id="main"></div>', () => boot + '\n    <div id="main"></div>');
}

function writeSite(dir) {
  if (!dir) throw new Error("usage: npm run site:pages -- <dx release web public directory>");
  const html = readFileSync(join(dir, "index.html"), "utf8");
  if (!html.includes('<div id="main"></div>') || !html.includes("<title>")) throw new Error("Missing dx mount or title");
  const { base, js } = siteEntry(html);
  const assets = readdirSync(join(dir, "assets"));
  // dx leaves old hashes in incremental builds. Follow the references in
  // the active JS and WASM so preload cannot fetch a second binary.
  function referencedAsset(entry, pattern) {
    const bytes = readFileSync(join(dir, "assets", entry));
    const matches = assets.filter((name) => pattern.test(name) && bytes.includes(name));
    if (matches.length !== 1) throw new Error(`Expected one ${pattern} asset referenced by ${entry}`);
    return matches[0];
  }
  const wasm = referencedAsset(js, /\.wasm$/);
  const css = referencedAsset(wasm, /^site\.generated.*\.css$/);
  // Strip our own insertions so re-running the writer is deterministic.
  const template = html.replace(/<title>[^<]*<\/title>\s*<meta name="description"[^>]*>\s*<link rel="stylesheet"[^>]*>\s*<link rel="preload"[^>]*>/, "<title></title>")
    .replace(/<div id="site-boot-shell"[\s\S]*?(?=<div id="main">)/, "");
  const routes = pages();
  const catalog = new Map(routes.map((entry) => [entry[0], entry]));
  for (const page of routes) {
    const [path, , , next] = page;
    const links = [...new Set([next, "", "blocks", "docs/getting-started", "docs/theming"])]
      .filter((route) => route !== path).map((route) => catalog.get(route));
    const output = path === "404.html" ? dir : join(dir, path);
    mkdirSync(output, { recursive: true });
    writeFileSync(join(output, path === "404.html" ? path : "index.html"), renderPage(template, { base, css, wasm }, page, links));
  }
  console.log(`Wrote ${routes.length - 1} routes and 404.html at ${base}/ in ${dir}`);
}

if (process.argv[1] && resolve(process.argv[1]) === fileURLToPath(import.meta.url)) writeSite(process.argv[2]);
