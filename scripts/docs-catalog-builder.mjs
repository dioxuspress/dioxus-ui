import { readFileSync, readdirSync } from "node:fs";
import { dirname, join } from "node:path";
import { fileURLToPath } from "node:url";

const defaultRepoRoot = dirname(dirname(fileURLToPath(import.meta.url)));

export const catalogCategories = [
  { id: "actions", label: "Actions" },
  { id: "forms", label: "Forms" },
  { id: "overlays", label: "Overlays" },
  { id: "navigation", label: "Navigation" },
  { id: "layout", label: "Layout" },
  { id: "data-display", label: "Data Display" },
  { id: "feedback", label: "Feedback" },
  { id: "messaging", label: "Messaging" },
];

const componentCategories = {
  accordion: "layout",
  alert: "feedback",
  "alert-dialog": "overlays",
  "aspect-ratio": "layout",
  attachment: "messaging",
  avatar: "data-display",
  badge: "data-display",
  breadcrumb: "navigation",
  bubble: "messaging",
  button: "actions",
  "button-group": "actions",
  calendar: "forms",
  card: "layout",
  carousel: "layout",
  chart: "data-display",
  checkbox: "forms",
  "code-tabs": "navigation",
  collapsible: "layout",
  "color-picker": "forms",
  combobox: "overlays",
  command: "actions",
  "context-menu": "overlays",
  "data-table": "data-display",
  "date-picker": "forms",
  "date-time-picker": "forms",
  dialog: "overlays",
  direction: "layout",
  drawer: "overlays",
  dropdown: "overlays",
  empty: "data-display",
  field: "forms",
  "hover-card": "overlays",
  input: "forms",
  "input-group": "forms",
  "input-otp": "forms",
  item: "layout",
  kbd: "actions",
  label: "forms",
  marker: "messaging",
  menubar: "overlays",
  message: "messaging",
  "message-scroller": "messaging",
  "native-select": "forms",
  "navigation-menu": "navigation",
  pagination: "navigation",
  popover: "overlays",
  progress: "data-display",
  "radio-group": "forms",
  resizable: "layout",
  "scroll-area": "layout",
  select: "forms",
  separator: "layout",
  sheet: "overlays",
  sidebar: "navigation",
  skeleton: "feedback",
  slider: "forms",
  sonner: "feedback",
  spinner: "feedback",
  switch: "forms",
  table: "data-display",
  tabs: "navigation",
  textarea: "forms",
  toast: "feedback",
  "theme-controller": "actions",
  menu: "navigation",
  mockup: "layout",
  toggle: "actions",
  "toggle-group": "actions",
  toolbar: "actions",
  tooltip: "overlays",
  tree: "navigation",
  typography: "data-display",
  fab: "actions",
  dock: "navigation",
  swap: "actions",
  "file-input": "forms",
  "tags-input": "forms",
  "number-input": "forms",
  rating: "forms",
  diff: "data-display",
  countdown: "data-display",
  "radial-progress": "data-display",
  status: "feedback",
  indicator: "layout",
  steps: "navigation",
  timeline: "data-display",
  stat: "data-display",
  mask: "layout",
  stack: "layout",
  "hover-gallery": "data-display",
  "hover-3d": "data-display",
  "text-rotate": "data-display",
  aura: "layout",
  filter: "forms",
  link: "navigation",
  loading: "feedback",
  join: "layout",
  navbar: "navigation",
  hero: "layout",
  footer: "layout",
  megamenu: "navigation",
  validator: "forms",
};

const categoryLabels = new Map(catalogCategories.map((category) => [category.id, category.label]));

// Registry JSON and templates ship inside the CLI crate; registry `source`
// paths are relative to it.
const cliRoot = "crates/dioxus-shadcn-cli";

function namesFromFiles(repoRoot, dir, extension) {
  return readdirSync(join(repoRoot, dir))
    .filter((file) => file.endsWith(extension))
    .map((file) => file.slice(0, -extension.length))
    .sort();
}

function normalize(name) {
  return name.replaceAll("_", "-");
}

// Acronyms in slugs keep their capitals, as in the component docs' headings.
const acronyms = new Set(["otp"]);

function titleCase(name) {
  return name
    .split("-")
    .map((part) => (acronyms.has(part) ? part.toUpperCase() : `${part.slice(0, 1).toUpperCase()}${part.slice(1)}`))
    .join(" ");
}

function categoryAnchor(category) {
  return `category-${category}`;
}

function parseCargoFeatures(repoRoot) {
  const cargo = readFileSync(join(repoRoot, "crates/dioxus-shadcn/Cargo.toml"), "utf8");
  const featureBlock = cargo.split(/\n\[features\]\n/)[1]?.split(/\n\[/)[0] ?? "";

  return [...featureBlock.matchAll(/^([a-zA-Z0-9_-]+)\s*=/gm)]
    .map((match) => match[1])
    .filter((name) => name !== "default")
    .sort();
}

// Parse every line in the examples! invocation. Independently enumerate the
// files so an omitted declaration cannot reduce the number of tested demos.
export function siteExamples(repoRoot = defaultRepoRoot) {
  const dir = "site/src/examples";
  const source = readFileSync(join(repoRoot, dir, "mod.rs"), "utf8");
  const block = /^examples! \{\r?\n([\s\S]*?)^\}/m.exec(source);
  if (!block) throw new Error("Missing examples! list");
  const { catalog, featureNames } = buildDocsCatalog({ repoRoot });
  const slugs = new Map(catalog.map(({ slug, crate_feature }) => [slug, crate_feature]));
  const files = new Set(namesFromFiles(repoRoot, dir, ".rs").filter((name) => name !== "mod"));
  const examples = [];
  for (const line of block[1].trim().split(/\r?\n/)) {
    const match = /^(\w+) => (\w+)(\(zh\))?, "([a-z0-9-]+)", "([^"]+)"(?:, (\[[^\]]+\]))?(?:, web = (\[.+\]))?;$/.exec(line.trim());
    if (!match) throw new Error(`Invalid example declaration: ${line}`);
    const [, module, demo, lang, slug, title, extra, web] = match;
    if (!files.delete(module)) throw new Error(`Missing or duplicate example file: ${module}`);
    const extras = JSON.parse(extra ?? "[]");
    const features = [slug, ...extras].map((name) => {
      const feature = slugs.get(name);
      if (!feature || !featureNames.includes(feature)) throw new Error(`${module}: unknown component ${name}`);
      return feature;
    });
    if (new Set(features).size !== features.length || extras.some((name, i) => i && name < extras[i - 1])) {
      throw new Error(`${module}: expected distinct components with sorted extras`);
    }
    examples.push({ module, demo, bilingual: Boolean(lang), slug, title, features, web: JSON.parse(web ?? "[]") });
  }
  if (files.size) throw new Error(`Missing example declarations: ${[...files].join(", ")}`);
  for (const slug of slugs.keys()) {
    if (!examples.some((example) => example.slug === slug)) throw new Error(`No examples for ${slug}`);
  }
  return examples;
}

// Resolve only the imports at the start of each demo. The rest of the file,
// including code in string literals, must still be the live example's body.
export function sourceCopies(repoRoot = defaultRepoRoot) {
  const cli = join(repoRoot, "crates/dioxus-shadcn-cli");
  const guideVersion = versionRequirement(repoRoot);
  const entries = new Map();
  for (const dir of ["registry", "helpers", "blocks"]) {
    for (const file of readdirSync(join(cli, dir))) {
      if (file === "schema.json" || !file.endsWith(".json")) continue;
      const entry = JSON.parse(readFileSync(join(cli, dir, file), "utf8"));
      entries.set(entry.name, { ...entry, dir });
    }
  }
  function dependencies(features) {
    const deps = new Set(features);
    for (const name of deps) {
      for (const dep of entries.get(name).dependencies) deps.add(dep);
    }
    return deps;
  }
  // The crate's public re-exports already resolve aliases such as
  // OverlaySide as TooltipSide and distinguish calendar from calendar_grid.
  const lib = readFileSync(join(repoRoot, "crates/dioxus-shadcn/src/lib.rs"), "utf8");
  const exports = new Map();
  // The standalone core re-export lives alongside the copied class utilities.
  exports.set("UiDensity", { owner: "utils", item: "UiDensity" });
  for (const [, owner, list] of lib.matchAll(/^pub use (\w+)::\{([^}]+)\};/gm)) {
    for (const item of list.split(",").map((part) => part.trim()).filter(Boolean)) {
      const name = item.split(" as ").at(-1);
      if (exports.has(name)) throw new Error("Ambiguous example export: " + name);
      exports.set(name, { owner, item });
    }
  }
  function resolveCopy(example, source) {
    const { module, features } = example;
    const matches = [...source.matchAll(/^use dioxus_shadcn::([\w\s,{}]+);/gm)];
    if (matches.length !== 1) throw new Error(module + ": expected one flat dioxus_shadcn import");
    const groups = new Map();
    for (const name of matches[0][1].replace(/[{}\s]/g, "").split(",").filter(Boolean)) {
      const entry = exports.get(name);
      if (!entry) throw new Error(module + ": unknown import " + name);
      // Primitive types are inlined separately into each copied control.
      const owner = entry.owner === "dioxus_shadcn_primitives"
        ? example.slug.replaceAll("-", "_") : entry.owner;
      if (!groups.has(owner)) groups.set(owner, []);
      groups.get(owner).push(entry.item);
    }
    const imports = [...groups].map(([owner, items]) => {
      const names = items.length === 1 ? items[0] : "{" + items.join(", ") + "}";
      return "use crate::components::ui::" + owner + "::" + names + ";";
    }).join("\n");
    const body = source.replace(matches[0][0], imports);
    const deps = dependencies(features);
    const script = deps.has("script");
    // The guide accepts dxui 0.11.0, which also copies Checkbox and Command
    // with Data Table. Keep local install checks on the actual dependency set.
    const siteScript = script || (guideVersion === "0.11" && deps.has("data-table"));
    return { ...example, imports, body, script, siteScript, density: deps.has("density") };
  }
  const examples = siteExamples(repoRoot).map((example) => resolveCopy(example,
    readFileSync(join(repoRoot, "site/src/examples", example.module + ".rs"), "utf8")));
  const settings = resolveCopy({
    module: "home_settings", features: ["badge", "button", "card", "dialog", "switch"],
  }, readFileSync(join(repoRoot, "examples/web-demo/src/bin/visual/settings.rs"), "utf8"));
  const roots = [...entries.values()]
    .filter(({ dir }) => dir !== "helpers")
    .map(({ name, files, dependencies: direct }) => ({
      module: name, features: [name], direct, script: dependencies([name]).has("script"), block: files[0].target.startsWith("src/blocks/"),
    }));
  return { examples, roots, settings };
}

function parseLibModules(repoRoot) {
  const lib = readFileSync(join(repoRoot, "crates/dioxus-shadcn/src/lib.rs"), "utf8");
  return [...lib.matchAll(/^pub mod ([a-zA-Z0-9_]+);/gm)]
    .map((match) => normalize(match[1]))
    .sort();
}

function readRegistryEntry(repoRoot, name) {
  const registryPath = join(repoRoot, cliRoot, "registry", `${name}.json`);
  return JSON.parse(readFileSync(registryPath, "utf8"));
}

function sourceStats(repoRoot, sourcePath) {
  if (!sourcePath) {
    return {
      bytes: undefined,
      lines: undefined,
    };
  }

  const source = readFileSync(join(repoRoot, sourcePath), "utf8");

  return {
    bytes: Buffer.byteLength(source, "utf8"),
    lines: source.length === 0 ? 0 : source.split("\n").length,
  };
}

export function readWorkspaceVersion(repoRoot = defaultRepoRoot) {
  const cargo = readFileSync(join(repoRoot, "Cargo.toml"), "utf8");
  const workspace = cargo.split("[workspace.package]")[1]?.split(/\n\[/)[0];
  const match = /^version = "(\d+\.\d+\.\d+)"/m.exec(workspace ?? "");
  if (!match) throw new Error("Missing workspace.package.version in Cargo.toml");
  return match[1];
}

export function versionRequirement(repoRoot = defaultRepoRoot) {
  return readWorkspaceVersion(repoRoot).split(".").slice(0, 2).join(".");
}

function buildCatalogItems(repoRoot, publicComponentNames) {
  const version = versionRequirement(repoRoot);
  return publicComponentNames.map((name) => {
    const entry = readRegistryEntry(repoRoot, name);
    const primaryFile = entry.files?.[0];
    const crateImport = name.replaceAll("-", "_");
    const category = componentCategories[name];
    const templatePath = primaryFile ? `${cliRoot}/${primaryFile.source}` : undefined;
    const stats = sourceStats(repoRoot, templatePath);

    return {
      name,
      category,
      category_label: categoryLabels.get(category),
      description: entry.description,
      registry_path: `${cliRoot}/registry/${name}.json`,
      template_path: templatePath,
      docs_path: `docs/components/${name}.md`,
      markdown_path: `docs/components/${name}.md`,
      docs_route: `/components/${name}`,
      category_anchor: category ? categoryAnchor(category) : undefined,
      category_route: category ? `/components#${categoryAnchor(category)}` : undefined,
      source_route: `/components/${name}/source`,
      source_preview_route: `/components/${name}/source`,
      source_preview_path: templatePath,
      source_preview_target: primaryFile?.target,
      source_preview_language: "rust",
      source_preview_lines: stats.lines,
      source_preview_bytes: stats.bytes,
      crate_feature: name,
      crate_module: `crates/dioxus-shadcn/src/${crateImport}.rs`,
      source_copy_target: primaryFile?.target,
      slug: name,
      title: titleCase(name),
      crate_import: crateImport,
      source_copy_command: `dxui add ${name}`,
      crate_feature_toml: `dioxus-shadcn = { version = "${version}", default-features = false, features = ["${name}"] }`,
    };
  });
}

export function buildDocsCatalog(options = {}) {
  const repoRoot = options.repoRoot ?? defaultRepoRoot;
  // Helpers (RFC 0074) are registry entries that `dxui list` does not show;
  // most copy a crate module that is not a component.
  const sourceCopyHelpers = new Set(
    options.sourceCopyHelpers ?? namesFromFiles(repoRoot, `${cliRoot}/helpers`, ".json"),
  );
  const registryNames = [
    ...namesFromFiles(repoRoot, `${cliRoot}/registry`, ".json").filter((name) => name !== "schema"),
    ...sourceCopyHelpers,
  ].sort();
  const templateNames = namesFromFiles(repoRoot, `${cliRoot}/templates`, ".rs").map(normalize);
  const crateModuleNames = namesFromFiles(repoRoot, "crates/dioxus-shadcn/src", ".rs")
    .map(normalize)
    .filter((name) => name !== "lib" && !sourceCopyHelpers.has(name));
  const docsNames = namesFromFiles(repoRoot, "docs/components", ".md");
  const featureNames = parseCargoFeatures(repoRoot);
  const libModuleNames = parseLibModules(repoRoot);
  const publicComponentNames = registryNames.filter((name) => !sourceCopyHelpers.has(name));
  const catalog = buildCatalogItems(repoRoot, publicComponentNames);
  const categoryIds = catalogCategories.map((category) => category.id);
  const missingCategoryNames = publicComponentNames.filter((name) => !componentCategories[name]);
  const unknownCategoryNames = catalog
    .filter((item) => item.category && !categoryIds.includes(item.category))
    .map((item) => item.name);
  const docsRoutes = catalog.map((item) => item.docs_route);
  const duplicateDocsRoutes = docsRoutes.filter((route, index) => docsRoutes.indexOf(route) !== index);
  const sourceRoutes = catalog.map((item) => item.source_route);
  const duplicateSourceRoutes = sourceRoutes.filter((route, index) => sourceRoutes.indexOf(route) !== index);
  const sourcePreviewRoutes = catalog.map((item) => item.source_preview_route);
  const duplicateSourcePreviewRoutes = sourcePreviewRoutes
    .filter((route, index) => sourcePreviewRoutes.indexOf(route) !== index);

  return {
    repoRoot,
    catalog,
    catalogCategories,
    registryNames,
    templateNames,
    crateModuleNames,
    docsNames,
    featureNames,
    libModuleNames,
    publicComponentNames,
    sourceCopyHelpers,
    missingCategoryNames,
    unknownCategoryNames,
    duplicateDocsRoutes: [...new Set(duplicateDocsRoutes)].sort(),
    duplicateSourceRoutes: [...new Set(duplicateSourceRoutes)].sort(),
    duplicateSourcePreviewRoutes: [...new Set(duplicateSourcePreviewRoutes)].sort(),
    summary: {
      publicComponents: catalog.length,
      registryEntries: registryNames.length,
      sourceCopyHelpers: [...sourceCopyHelpers],
      templates: templateNames.length,
      crateModules: crateModuleNames.length,
      crateFeatures: featureNames.length,
      componentDocs: catalog.filter((item) => docsNames.includes(item.name)).length,
      catalogCategories: catalogCategories.length,
      docsRoutes: docsRoutes.length,
      sourcePreviewRoutes: sourcePreviewRoutes.length,
    },
  };
}
