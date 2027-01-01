use std::fs;
use std::path::{Path, PathBuf};
use std::process::Command;

const CSS: &str = "assets/dioxus-shadcn.css";
const UI: &str = "src/components/ui/mod.rs";

fn project(name: &str) -> PathBuf {
  let root = std::env::temp_dir().join(format!("dxui-{name}-{}", std::process::id()));
  fs::create_dir(&root).unwrap();
  root
}

fn package(root: &Path, name: &str, dependencies: &str) {
  fs::create_dir_all(root.join("src")).unwrap();
  fs::write(root.join("src/lib.rs"), "").unwrap();
  fs::write(root.join("Cargo.toml"), format!(
    "[package]\nname = \"{name}\"\nversion = \"0.1.0\"\nedition = \"2021\"\n\n[dependencies]\n{dependencies}\n"
  )).unwrap();
}

fn cli(root: &Path, args: &[&str], success: bool) -> String {
  let output = Command::new(env!("CARGO_BIN_EXE_dxui"))
    .args(args)
    .arg("--root")
    .arg(root)
    .env("CARGO_NET_OFFLINE", "true")
    .output()
    .unwrap();
  let text = format!(
    "{}{}",
    String::from_utf8_lossy(&output.stdout),
    String::from_utf8_lossy(&output.stderr)
  );
  assert_eq!(output.status.success(), success, "{args:?} {text}");
  text
}

#[test]
fn copy_skips_unresolvable_cargo_and_preserves_edits() {
  let root = project("offline-copy");
  let manifest = "[dependencies]\ndioxus-shadcn = { path = 'missing' }\n";
  fs::write(root.join("Cargo.toml"), manifest).unwrap();
  cli(&root, &["init", "--copy"], true);
  assert!(root.join(UI).is_file());
  assert!(root.join(CSS).is_file());
  fs::write(root.join(UI), "// edited").unwrap();
  fs::write(root.join(CSS), "@source \"../vendor/dioxus-shadcn/src\";\n").unwrap();
  cli(&root, &["init", "--copy"], true);
  assert_eq!(fs::read_to_string(root.join("Cargo.toml")).unwrap(), manifest);
  assert!(!root.join("Cargo.lock").exists());
  assert_eq!(fs::read_to_string(root.join(UI)).unwrap(), "// edited");
  assert_eq!(
    fs::read_to_string(root.join(CSS)).unwrap(),
    "@source \"../vendor/dioxus-shadcn/src\";\n"
  );
  fs::remove_dir_all(root).unwrap();
}

#[test]
fn renamed_library_directory_does_not_duplicate_scan_lines() {
  let root = project("renamed-dir");
  package(&root, "app", "dioxus-shadcn = { path = 'vendor/ui' }");
  package(&root.join("vendor/ui"), "dioxus-shadcn", "");
  for _ in 0..2 {
    cli(&root, &["init", "--crate"], true);
  }
  let css = fs::read_to_string(root.join(CSS)).unwrap();
  assert_eq!(css.matches("@source \"../vendor/ui/src\";").count(), 1);
  fs::remove_dir_all(root).unwrap();
}

#[test]
fn invalid_modes_and_missing_dependency_do_not_scaffold() {
  let root = project("invalid-init");
  for flags in [["--copy", "--crate"], ["--crate", "--copy"]] {
    let error = cli(&root, &["init", flags[0], flags[1]], false);
    assert!(error.contains("--copy") && error.contains("--crate"), "{error}");
  }
  assert!(cli(&root, &["init", "--crate"], false).contains("Cargo.toml"));
  package(&root, "app", "");
  assert!(cli(&root, &["init", "--crate"], false).contains("dioxus-shadcn"));
  assert!(!root.join("assets").exists());
  assert!(!root.join(UI).exists());
  fs::remove_dir_all(root).unwrap();
}

#[test]
fn explicit_crate_selects_the_member_and_preserves_mixed_projects() {
  let root = project("workspace-init");
  let app = root.join("app");
  let sibling = root.join("sibling");
  let library = root.join("dioxus-shadcn");
  package(&library, "dioxus-shadcn", "");
  package(&sibling, "sibling", "");
  package(&app, "app", "ui.workspace = true");
  fs::write(root.join("Cargo.toml"), "[workspace]\nmembers = ['app', 'sibling', 'dioxus-shadcn']\nresolver = '2'\n[workspace.dependencies]\nui = { package = 'dioxus-shadcn', path = 'dioxus-shadcn' }\n").unwrap();
  assert!(cli(&sibling, &["init", "--crate"], false).contains("dioxus-shadcn"));
  assert!(!sibling.join("assets").exists());
  cli(&app, &["init", "--crate"], true);
  assert!(!app.join(UI).exists());
  cli(&app, &["init", "--copy"], true);
  fs::write(app.join(UI), "// local").unwrap();
  let css =
    fs::read_to_string(app.join(CSS)).unwrap() + "@source \"../app\";\n.local {color:red}\n";
  fs::write(app.join(CSS), &css).unwrap();
  let moved = root.with_extension("moved");
  fs::rename(&root, &moved).unwrap();
  let app = moved.join("app");
  for _ in 0..2 {
    cli(&app, &["init", "--crate"], true);
  }
  let refreshed = fs::read_to_string(app.join(CSS)).unwrap();
  let expected = fs::canonicalize(&moved).unwrap().to_string_lossy().replace('\\', "/");
  assert!(refreshed.contains(&format!("{expected}/dioxus-shadcn/src")));
  assert_eq!(
    refreshed.replace(&expected, "ROOT"),
    css.replace(&expected.replace(".moved", ""), "ROOT")
  );
  assert_eq!(fs::read_to_string(app.join(UI)).unwrap(), "// local");
  fs::remove_dir_all(moved).unwrap();
}

#[cfg(unix)]
#[test]
fn init_checks_all_destinations_before_writing() {
  let root = project("init-symlink");
  fs::create_dir(root.join("src")).unwrap();
  std::os::unix::fs::symlink(&root, root.join("src/components")).unwrap();
  assert!(cli(&root, &["init", "--copy"], false).contains("symbolic link"));
  assert!(!root.join("assets").exists());
  fs::remove_dir_all(root).unwrap();
}

fn resolve(root: &Path) {
  let output = Command::new(env!("CARGO"))
    .current_dir(root)
    .args(["metadata", "--offline", "--format-version=1"])
    .output()
    .unwrap();
  assert!(output.status.success(), "{}", String::from_utf8_lossy(&output.stderr));
}

fn consumer(name: &str, features: &str) -> PathBuf {
  let root = project(name);
  let workspace = Path::new(env!("CARGO_MANIFEST_DIR")).parent().unwrap().parent().unwrap();
  let library = workspace.join("crates/dioxus-shadcn").to_string_lossy().replace('\\', "/");
  package(
    &root,
    "consumer",
    &format!(
      "ui = {{ package = 'dioxus-shadcn', path = '{library}', features = [{features}] }}\ndioxus = '0.7'"
    ),
  );
  fs::copy(workspace.join("Cargo.lock"), root.join("Cargo.lock")).unwrap();
  resolve(&root);
  root
}

const SCOPED: &[&str] = &["init", "--crate", "--scoped"];

#[test]
fn scoped_switches_preserve_custom_css_and_copies() {
  let root = consumer("scoped", "'button'");
  cli(&root, &["init", "--copy"], true);
  let custom =
    "@import \"tailwindcss\";\r\n@source '../other';\r\n/* my theme */\n.local{color:red}";
  fs::write(root.join(CSS), custom).unwrap();
  fs::write(root.join(UI), "// keep").unwrap();
  cli(&root, SCOPED, true);
  let button = fs::read_to_string(root.join(CSS)).unwrap();
  assert!(button.contains("@source not ") && button.contains("/button.rs\";"));
  assert!(button.contains("/density.rs\";") && !button.contains("/dialog.rs"));
  assert!(button.ends_with(&custom[custom.find("@source").unwrap()..]));
  for args in [SCOPED, &["init"][..]] {
    cli(&root, args, true);
    assert_eq!(fs::read_to_string(root.join(CSS)).unwrap(), button);
  }
  let manifest = fs::read_to_string(root.join("Cargo.toml")).unwrap();
  fs::write(root.join("Cargo.toml"), manifest.replace("'button'", "'date-picker'")).unwrap();
  resolve(&root);
  let report = cli(&root, SCOPED, true);
  assert!(report.contains("calendar") && report.contains("date-picker"));
  let picker = fs::read_to_string(root.join(CSS)).unwrap();
  for file in ["date_picker", "calendar", "anchored_overlay", "script", "density"] {
    assert!(picker.contains(&format!("/{file}.rs\";")), "{file}");
  }
  assert!(!picker.contains("/button.rs"));
  cli(&root, &["init", "--crate"], true);
  let broad = fs::read_to_string(root.join(CSS)).unwrap();
  assert!(broad.contains("/dioxus-shadcn/src\";") && !broad.contains(".rs\";"));
  cli(&root, &["init", "--crate"], true);
  assert_eq!(fs::read_to_string(root.join(CSS)).unwrap(), broad);
  cli(&root, SCOPED, true);
  assert_eq!(fs::read_to_string(root.join(CSS)).unwrap(), picker);
  assert_eq!(fs::read_to_string(root.join(UI)).unwrap(), "// keep");
  fs::remove_dir_all(root).unwrap();
}

#[test]
fn scoped_fails_closed_on_ambiguous_inputs() {
  let root = consumer("bad-scan", "");
  for args in [&["init", "--scoped"][..], &["init", "--scoped", "--copy"]] {
    assert!(cli(&root, args, false).contains("--crate"));
  }
  assert!(!root.join("assets").exists());
  cli(&root, SCOPED, true);
  let default = fs::read_to_string(root.join(CSS)).unwrap();
  assert!(default.contains("/density.rs\";") && !default.contains("/button.rs"));
  for css in [
    "@import \"tailwindcss\";\n@source \"/old/dioxus-shadcn-0.11.0/src\";\n".to_string(),
    default.replace("/* dxui:end */", ""),
    default.replace("/* dxui:begin */", ""),
    default.repeat(2),
    default.replace("/* dxui:end */", ".mine {}\n/* dxui:end */"),
  ] {
    fs::write(root.join(CSS), &css).unwrap();
    assert!(cli(&root, SCOPED, false).contains("dxui init --crate"));
    assert_eq!(fs::read_to_string(root.join(CSS)).unwrap(), css);
  }
  fs::remove_dir_all(root).unwrap();
}

#[test]
fn scoped_rejects_unknown_layout_before_writing() {
  let root = project("unsupported-scan");
  package(&root, "app", "dioxus-shadcn = { path = 'vendor', features = ['button'] }");
  let vendor = root.join("vendor");
  package(&vendor, "dioxus-shadcn", "\n[features]\nbutton = []");
  let manifest = vendor.join("Cargo.toml");
  let text = fs::read_to_string(&manifest).unwrap();
  let set_version = |version: &str| {
    fs::write(&manifest, text.replace("0.1.0", version)).unwrap();
  };
  set_version("0.12.0");
  resolve(&root);
  let error = cli(&root, SCOPED, false);
  assert!(error.contains("unsupported dioxus-shadcn module layout"));
  assert!(error.contains("dxui init --crate"));
  assert!(!root.join("assets").exists());
  let src = vendor.join("src");
  fs::write(src.join("density.rs"), "").unwrap();
  fs::write(src.join("button.rs"), "").unwrap();
  let layout = "pub mod density;\n#[cfg(feature = \"button\")]\npub mod button;\n";
  fs::write(src.join("lib.rs"), layout).unwrap();
  for version in ["0.11.1", "0.12.0", "0.13.0"] {
    set_version(version);
    resolve(&root);
    assert!(cli(&root, SCOPED, true).contains(version));
    let css = fs::read_to_string(root.join(CSS)).unwrap();
    assert!(css.contains("/button.rs") && css.contains("/density.rs"));
  }
  set_version("0.14.0");
  resolve(&root);
  let before = snapshot(&root);
  assert!(cli(&root, SCOPED, false).contains("unsupported dioxus-shadcn version"));
  assert_eq!(snapshot(&root), before);
  set_version("0.12.0");
  resolve(&root);
  for extra in [
    "#[cfg(any(\nfeature = \"button\"\nmod hidden;\n",
    "#[cfg(feature = \"no\")]\n#[cfg(feature = \"button\")]\nmod button;\n",
    "#[cfg(feature = \"button\", feature = \"button\")]\nmod button;\n",
  ] {
    fs::write(src.join("lib.rs"), format!("{layout}{extra}")).unwrap();
    let before = snapshot(&root);
    for args in [SCOPED, &["add", "button"], &["theme", "add", "nord"]] {
      assert!(cli(&root, args, false).contains("gate"));
      assert_eq!(before, snapshot(&root));
    }
  }
  fs::remove_file(root.join("Cargo.lock")).unwrap();
  let before = snapshot(&root);
  assert!(cli(&root, SCOPED, false).contains("cargo fetch"));
  assert_eq!(before, snapshot(&root));
  fs::remove_dir_all(root).unwrap();
}

#[test]
fn scoped_rejects_target_only_resolution_and_preserves_broad_css() {
  let root = consumer("target-scan", "'button'");
  let manifest = fs::read_to_string(root.join("Cargo.toml")).unwrap();
  fs::write(
    root.join("Cargo.toml"),
    manifest.replace("[dependencies]", "[target.'cfg(unix)'.dependencies]"),
  )
  .unwrap();
  cli(&root, &["init", "--crate"], true);
  let css = fs::read_to_string(root.join(CSS)).unwrap();
  assert!(cli(&root, SCOPED, false).contains("target-specific"));
  assert_eq!(fs::read_to_string(root.join(CSS)).unwrap(), css);
  fs::remove_dir_all(root).unwrap();
}

#[test]
fn scoped_all_features_include_every_module() {
  let src = Path::new(env!("CARGO_MANIFEST_DIR")).parent().unwrap().join("dioxus-shadcn/src");
  let lib = syn::parse_file(&fs::read_to_string(src.join("lib.rs")).unwrap()).unwrap();
  let modules = lib
    .items
    .into_iter()
    .filter_map(|item| match item {
      syn::Item::Mod(module) => Some(module),
      _ => None,
    })
    .collect::<Vec<_>>();
  let features = modules
    .iter()
    .filter(|m| matches!(m.vis, syn::Visibility::Public(_)) && m.ident != "density")
    .map(|m| format!("'{}'", m.ident.to_string().replace('_', "-")))
    .collect::<Vec<_>>();
  let root = consumer("all-scan", &features.join(", "));
  cli(&root, SCOPED, true);
  let css = fs::read_to_string(root.join(CSS)).unwrap();
  for module in modules {
    assert!(css.contains(&format!("/{}.rs\";", module.ident)), "missing {}", module.ident);
  }
  fs::remove_dir_all(root).unwrap();
}

fn snapshot(root: &Path) -> Vec<(PathBuf, Vec<u8>)> {
  let mut entries = Vec::new();
  for entry in fs::read_dir(root).unwrap() {
    let path = entry.unwrap().path();
    if path.is_dir() {
      entries.extend(snapshot(&path));
      entries.push((path, Vec::new()));
    } else {
      entries.push((path.clone(), fs::read(path).unwrap()));
    }
  }
  entries.sort();
  entries
}

fn doctor(root: &Path, success: bool) -> String {
  let before = snapshot(root);
  let text = cli(root, &["doctor"], success);
  assert_eq!(before, snapshot(root), "doctor must leave the tree unchanged");
  text
}

#[test]
fn doctor_reports_mixed_roots_stale_scans_and_missing_files() {
  let root = consumer("doctor-mixed", "'date-picker'");
  cli(&root, SCOPED, true);
  let report = doctor(&root, true);
  for word in
    ["mode: crate", "calendar", "date-picker", "scoped", "dioxus-shadcn", env!("CARGO_PKG_VERSION")]
  {
    assert!(report.contains(word), "{word}: {report}");
  }
  cli(&root, &["add", "button"], true);
  let local = root.join("src/components/ui/button.rs");
  fs::write(&local, "// customized").unwrap();
  let report = doctor(&root, true);
  assert!(report.contains("mode: mixed") && report.contains("button"));
  let css = fs::read_to_string(root.join(CSS)).unwrap();
  fs::write(root.join(CSS), css.replace("calendar.rs", "stale.rs")).unwrap();
  assert!(doctor(&root, false).contains("dxui init --crate --scoped"));
  cli(&root, &["init", "--crate"], true);
  assert!(doctor(&root, true).contains("broad"));
  fs::remove_file(root.join("src/components/ui/class_merge.rs")).unwrap();
  fs::write(root.join(UI), "// missing declarations").unwrap();
  let report = doctor(&root, false);
  for word in ["class_merge.rs", "pub mod button", "dxui add button"] {
    assert!(report.contains(word), "{word}: {report}");
  }
  fs::remove_dir_all(root).unwrap();
}

#[test]
fn scoped_writes_match_manual_repair_in_both_directions() {
  let root = consumer("dialog-drift", "'button'");
  let sheet = root.join(CSS);
  let manifest = root.join("Cargo.toml");
  let button = fs::read_to_string(&manifest).unwrap();
  cli(&root, SCOPED, true);
  cli(&root, &["theme", "add", "nord"], true);
  let custom = "@source '../extra';\r\n.app { color: navy }";
  fs::write(&sheet, fs::read_to_string(&sheet).unwrap() + custom).unwrap();
  let initial = fs::read_to_string(&sheet).unwrap();
  fs::write(&manifest, button.replace("'button'", "'button', 'dialog'")).unwrap();
  for (enabled, args) in [(true, &["add", "label"][..]), (false, &["theme", "add", "nord"])] {
    if !enabled {
      fs::write(&manifest, &button).unwrap();
    }
    resolve(&root);
    let stale = fs::read(&sheet).unwrap();
    assert!(doctor(&root, false).contains("dxui init --crate --scoped"));
    cli(&root, SCOPED, true);
    let expected = fs::read_to_string(&sheet).unwrap();
    assert_eq!(expected.contains("/dialog.rs\";"), enabled);
    assert!(expected.ends_with(custom));
    cli(&root, SCOPED, true);
    assert_eq!(fs::read_to_string(&sheet).unwrap(), expected);
    fs::write(&sheet, stale).unwrap();
    cli(&root, args, true);
    assert_eq!(fs::read_to_string(&sheet).unwrap(), expected);
    assert!(doctor(&root, true).contains("mode: mixed"));
  }
  assert_eq!(fs::read_to_string(&sheet).unwrap(), initial);
  fs::remove_dir_all(root).unwrap();
}

#[test]
fn data_table_copies_only_required_modules_and_preserves_optional_ones() {
  let root = project("data-table");
  cli(&root, &["init", "--copy"], true);
  let report = cli(&root, &["add", "data-table"], true);
  let ui = root.join("src/components/ui");
  let files = snapshot(&ui).into_iter().map(|(path, _)| path).collect::<Vec<_>>();
  assert_eq!(
    files,
    ["class_merge.rs", "class_merge_table.rs", "data_table.rs", "mod.rs", "utils.rs"]
      .map(|file| ui.join(file))
  );
  assert!(!report.contains("serde"));
  cli(&root, &["diff", "data-table"], true);

  let report =
    cli(&root, &["add", "data-table", "table", "pagination", "checkbox", "command"], true);
  assert!(report.contains("serde"));
  for file in ["table.rs", "pagination.rs", "checkbox.rs", "command.rs"] {
    assert!(ui.join(file).is_file());
    fs::write(ui.join(file), "// customized").unwrap();
  }
  let before = snapshot(&ui);
  cli(&root, &["add", "data-table", "--overwrite"], true);
  assert_eq!(before, snapshot(&ui));
  cli(&root, &["diff", "data-table"], true);
  assert!(cli(&root, &["diff"], false).contains("checkbox.rs"));
  fs::remove_dir_all(root).unwrap();
}

#[test]
fn doctor_checks_copy_script_dependencies_and_does_not_create_a_lock() {
  let root = project("doctor-copy");
  package(&root, "app", "dioxus = '0.7'");
  cli(&root, &["init", "--copy"], true);
  cli(&root, &["add", "dialog"], true);
  assert!(!root.join("Cargo.lock").exists());
  assert!(doctor(&root, false).contains("Cargo.lock"));
  // A fresh resolve can reject the only cached version if it was yanked.
  let workspace_lock = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../Cargo.lock");
  fs::copy(workspace_lock, root.join("Cargo.lock")).unwrap();
  resolve(&root);
  let report = doctor(&root, false);
  for word in ["mode: copy", "serde", "serde_json", "wasm-bindgen", "Cargo.toml"] {
    assert!(report.contains(word), "{word}: {report}");
  }
  package(
    &root,
    "app",
    "dioxus = '0.7'\nserde = '1'\n[target.'cfg(target_arch = \"wasm32\")'.dependencies]\nserde_json = '1'\nwasm-bindgen = '0.2'",
  );
  resolve(&root);
  assert!(doctor(&root, true).contains("dialog"));
  let manifest = root.join("Cargo.toml");
  let healthy = fs::read_to_string(&manifest).unwrap();
  fs::write(
    &manifest,
    healthy.replace("cfg(target_arch = \"wasm32\")", "cfg(not(target_arch = \"wasm32\"))"),
  )
  .unwrap();
  assert!(doctor(&root, false).contains("wasm-bindgen"));
  fs::write(&manifest, healthy).unwrap();
  fs::remove_file(root.join(CSS)).unwrap();
  assert!(doctor(&root, false).contains("dxui init --copy"));
  fs::remove_dir_all(root).unwrap();
}

#[test]
fn doctor_rejects_an_unselected_workspace() {
  let root = project("doctor-virtual");
  package(&root.join("member"), "app", "");
  fs::write(root.join("Cargo.toml"), "[workspace]\nmembers = ['member']\nresolver = '2'\n")
    .unwrap();
  assert!(
    Command::new("cargo")
      .args(["generate-lockfile", "--offline"])
      .current_dir(&root)
      .status()
      .unwrap()
      .success()
  );
  assert!(doctor(&root, false).contains("--root"));
  fs::remove_dir_all(root).unwrap();
}
