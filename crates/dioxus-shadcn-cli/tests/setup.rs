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
