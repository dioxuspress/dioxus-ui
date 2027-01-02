#!/usr/bin/env node
import { mkdirSync, readdirSync, readFileSync, writeFileSync } from "node:fs";
import { join, resolve } from "node:path";
import { fileURLToPath } from "node:url";
import { buildDocsCatalog } from "./docs-catalog-builder.mjs";

export const siteOrigin = "https://dxui.dev";
const escapeHtml = (text) => text.replaceAll("&", "&amp;").replaceAll("<", "&lt;")
  .replaceAll(">", "&gt;").replaceAll('"', "&quot;").replaceAll("'", "&#39;");
const routeUrl = (base, path) => `${siteOrigin}${base}/${path ? path + "/" : ""}`;
const zh = JSON.parse(readFileSync(new URL("../site/i18n/zh/pages.json", import.meta.url), "utf8"));

// Keep the script identical on every route for CSP. Only the escaped HTML varies.
const bootLanguage = `<script>(() => {
  const shell = document.currentScript.parentElement;
  const tag = value => /^(zh|en)(?:[-_]|$)/i.exec(value?.trim())?.[1].toLowerCase();
  const query = tag(new URLSearchParams(location.search).get("lang"));
  let stored;
  try { stored = tag(localStorage.getItem("dxui-lang")); } catch {}
  if (query) for (const link of shell.querySelectorAll("a")) link.search = "?lang=" + query;
  if ((query || stored || tag(navigator.language || navigator.languages?.[0])) !== "zh") return;
  document.documentElement.lang = "zh-CN";
  for (const node of shell.querySelectorAll("[data-zh]")) node.textContent = node.dataset.zh;
  if (document.title !== "dioxus-shadcn") document.title = shell.querySelector("h1").textContent + " · dioxus-shadcn";
  document.querySelector('meta[name="description"]').content = shell.querySelector("p").textContent;
})();</script>`;

// Reuse the prefix dx compiled into the router and its hashed module URL.
export function siteEntry(html) {
  const match = html.match(/<script\b[^>]*\bsrc="((?:\/[\w.-]+)*)\/assets\/([\w.-]+\.js)"/);
  if (!match || match[1].split("/").includes("..")) throw new Error("Expected a local dx release module");
  return { base: match[1].replace(/\/\.$/, ""), js: match[2] };
}

function pages() {
  const blocks = new URL("../crates/dioxus-shadcn-cli/blocks/", import.meta.url);
  const list = [
    ["", "dioxus-shadcn", "Rust components for Dioxus 0.7. Enable just the Cargo features you need, or copy the source and style it with Tailwind CSS v4.", "components/dialog"],
    ["docs/getting-started", "Installation", "Use the components as copied source or as a crate dependency.", "components/button"],
    ["docs/theming", "Theming", "Try 33 presets on one form. Your edits stay in place and the rest of the site keeps its theme.", "components/theme-controller"],
    ["blocks", "Blocks", "Whole screens built from the components, copied into your app with their components.", "blocks/settings"],
    ["404.html", "Page not found", "This page does not exist. Browse the component catalog or check the address.", ""],
  ];
  for (const { slug, title, description } of buildDocsCatalog().catalog) {
    list.push(["components/" + slug, title, description, "docs/getting-started"]);
  }
  for (const file of readdirSync(blocks).filter((file) => file.endsWith(".json")).sort()) {
    const { name, description, dependencies } = JSON.parse(readFileSync(new URL(file, blocks), "utf8"));
    list.push(["blocks/" + name, name[0].toUpperCase() + name.slice(1), description, "components/" + dependencies[0]]);
  }
  return list;
}

export function renderPage(template, { base, css, wasm }, [path, name, summary], links) {
  const [zhName, zhSummary] = zh[path];
  const title = escapeHtml(path ? name + " · dioxus-shadcn" : name);
  const description = escapeHtml(summary);
  const canonical = path === "404.html"
    ? ""
    : `\n    <link rel="canonical" href="${escapeHtml(routeUrl(base, path))}">`;
  const head = `<title>${title}</title>
    <meta name="description" content="${description}">${canonical}
    <link rel="stylesheet" href="${base}/assets/${escapeHtml(css)}">
    <link rel="preload" href="${base}/assets/${escapeHtml(wasm)}" as="fetch" type="application/wasm" crossorigin>`;
  const nav = links.map(([route, label]) =>
    `<a class="underline underline-offset-4" href="${base}/${route ? escapeHtml(route) + "/" : ""}" data-zh="${escapeHtml(zh[route][0])}">${escapeHtml(label)}</a>`,
  ).join("\n        ");
  const boot = `<div id="site-boot-shell" class="min-h-screen bg-background text-foreground [:has([data-site-root])_&]:hidden">
      <header class="border-b border-border"><div class="mx-auto flex h-14 max-w-6xl items-center px-4 font-semibold">dioxus-shadcn</div></header>
      <main class="mx-auto max-w-6xl px-4 py-8${path ? " md:ps-72" : ""}">
        <h1 class="text-3xl font-bold" data-zh="${escapeHtml(zhName)}">${escapeHtml(name)}</h1>
        <p class="mt-2 text-lg text-muted-foreground" data-zh="${escapeHtml(zhSummary)}">${description}</p>
        <nav class="mt-6 flex flex-wrap gap-4 text-sm font-medium">${nav}</nav>
      </main>
      ${bootLanguage}
    </div>`;
  return template.replace(/<title>[^<]*<\/title>/, () => head)
    .replace(/(<link rel="icon" href=")(?:\/[\w.-]+)*\/(favicon\.(?:ico|svg)")/g, (_, start, file) => start + base + "/" + file)
    .replace('<div id="main"></div>', () => boot + '\n    <div id="main"></div>');
}

export function renderSitemap(base, routes) {
  const urls = routes
    .filter(([path]) => path !== "404.html")
    .map(([path]) => `  <url><loc>${escapeHtml(routeUrl(base, path))}</loc></url>`)
    .join("\n");
  return `<?xml version="1.0" encoding="UTF-8"?>\n<urlset xmlns="http://www.sitemaps.org/schemas/sitemap/0.9">\n${urls}\n</urlset>\n`;
}

export function renderRobots(base) {
  return `User-agent: *\nAllow: /\n\nSitemap: ${siteOrigin}${base}/sitemap.xml\n`;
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
  const template = html.replace(
    /<title>[^<]*<\/title>\s*<meta name="description"[^>]*>(?:\s*<link rel="canonical"[^>]*>)?\s*<link rel="stylesheet"[^>]*>\s*<link rel="preload"[^>]*>/,
    "<title></title>",
  )
    .replace(/<div id="site-boot-shell"[\s\S]*?(?=<div id="main">)/, "");
  const routes = pages();
  for (const [path] of routes) {
    if (!zh[path]?.[0] || !zh[path][1]) throw new Error(`Missing Chinese page metadata for /${path}`);
  }
  const catalog = new Map(routes.map((entry) => [entry[0], entry]));
  for (const page of routes) {
    const [path, , , next] = page;
    const links = [...new Set([next, "", "blocks", "docs/getting-started", "docs/theming"])]
      .filter((route) => route !== path).map((route) => catalog.get(route));
    const output = path === "404.html" ? dir : join(dir, path);
    mkdirSync(output, { recursive: true });
    writeFileSync(join(output, path === "404.html" ? path : "index.html"), renderPage(template, { base, css, wasm }, page, links));
  }
  writeFileSync(join(dir, "sitemap.xml"), renderSitemap(base, routes));
  writeFileSync(join(dir, "robots.txt"), renderRobots(base));
  console.log(`Wrote ${routes.length - 1} routes, 404.html, sitemap.xml and robots.txt at ${base}/ in ${dir}`);
}

if (process.argv[1] && resolve(process.argv[1]) === fileURLToPath(import.meta.url)) writeSite(process.argv[2]);
