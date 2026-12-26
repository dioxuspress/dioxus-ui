//! Read-only project checks. A customized copy is valid (use `diff` for content).
use super::{
  SCRIPT_CRATES, SCRIPT_TARGET, app_dependencies, app_path, cargo_metadata, crate_source,
  crate_source_paths, entry_files, load_blocks, load_registry, parse_mod_line, print_help,
  refresh_crate_sources, resolve_entries, scan, styled_dependency,
};
use serde_json::Value;
use std::collections::BTreeSet;
use std::error::Error;
use std::ffi::OsString;
use std::fs;
use std::path::Path;

fn read(root: &Path, file: &str) -> Result<String, Box<dyn Error>> {
  let path = app_path(root, Path::new(file))?;
  match fs::read_to_string(&path) {
    Ok(text) => Ok(text),
    Err(error) if error.kind() == std::io::ErrorKind::NotFound => Ok(String::new()),
    Err(error) => Err(format!("cannot read {}: {error}", path.display()).into()),
  }
}

pub(super) fn run(args: &[OsString]) -> Result<(), Box<dyn Error>> {
  let root = match args {
    [] => std::env::current_dir()?,
    [flag, path] if flag == "--root" => fs::canonicalize(path)?,
    [flag] if flag == "--help" || flag == "-h" => {
      print_help();
      return Ok(());
    }
    _ => return Err("usage: dxui doctor [--root <path>]".into()),
  };
  println!("app: {}", root.display());
  let metadata = cargo_metadata(&root, &["--locked", "--offline"]).map_err(|error| {
    format!("{error}\nCheck the app Cargo.toml, Cargo.lock and cached dependencies. Run `cargo fetch` in the app before retrying.")
  })?;
  let css = read(&root, "assets/dioxus-shadcn.css")?;
  let scoped = scan::is_scoped(&css);
  let package = styled_dependency(&metadata, scoped)?;
  let ui = read(&root, "src/components/ui/mod.rs")?;
  let blocks = read(&root, "src/blocks/mod.rs")?;
  // Inspect both sides. A deleted declaration would hide the orphaned file
  // from the normal `dxui diff` discovery path.
  let mut names = Vec::new();
  for (entries, declarations) in [(load_registry()?, &ui), (load_blocks()?, &blocks)] {
    let declared = declarations.lines().filter_map(parse_mod_line).collect::<BTreeSet<_>>();
    for entry in entries {
      if declared.contains(&entry.name.replace('-', "_"))
        || entry.files.iter().any(|file| root.join(&file.target).is_file())
      {
        names.push(entry.name);
      }
    }
  }
  let copies = !names.is_empty() || root.join("src/components/ui/mod.rs").is_file();
  let mode = match (package.is_some(), copies) {
    (true, true) => "mixed",
    (true, false) => "crate",
    (false, true) => "copy",
    (false, false) => {
      return Err(
        "no setup found, run `dxui init --copy` or add dioxus-shadcn and run `dxui init --crate`"
          .into(),
      );
    }
  };
  println!("mode: {mode}\ncopied roots: [{}]", names.join(", "));
  let mut issues = Vec::new();
  if let Some(package) = package {
    let source = crate_source(package, &root)?;
    let features = scan::features(&metadata, package)?;
    let (label, repair) = if scoped {
      ("scoped", "dxui init --crate --scoped")
    } else {
      ("broad", "dxui init --crate")
    };
    println!("{} ({source})\nfeatures: [{}]\nscan: {label}", package["id"], features.join(", "));
    let stale = if scan::managed(&css) {
      let lines = if scoped {
        scan::scoped(package, &features, &source)
          .map_err(|error| format!("{error}. Use `dxui init --crate` for a broad scan"))?
      } else {
        format!("@source \"{source}\";\n")
      };
      scan::update(&css, &source, &lines)
        .map_err(|error| format!("{error}, then run `{repair}`"))?
        != css
    } else {
      refresh_crate_sources(&css, &[source]).is_some()
    };
    if stale {
      issues.push(format!("missing or stale assets/dioxus-shadcn.css scan, run `{repair}`"));
    }
  } else if scan::managed(&css) || !crate_source_paths(&css).is_empty() {
    issues.push("orphaned crate scan in assets/dioxus-shadcn.css, review the @source lines or restore the dependency".to_owned());
  } else if css.trim().is_empty() {
    issues.push(
      "missing stylesheet, run `dxui init --copy` or restore assets/dioxus-shadcn.css".to_owned(),
    );
  }

  if copies {
    let resolved = resolve_entries(&names)?;
    let files = entry_files(&resolved);
    let mut missing = Vec::new();
    for (_, target) in &files {
      let path = app_path(&root, Path::new(target))?;
      if !path.is_file() {
        missing.push(target.to_string());
      }
      let declarations = if target.starts_with("src/blocks/") { &blocks } else { &ui };
      if let Some(module) = path.file_stem().and_then(|s| s.to_str())
        && target.ends_with(".rs")
        && !declarations.lines().filter_map(parse_mod_line).any(|name| name == module)
      {
        missing.push(format!("pub mod {module};"));
      }
    }
    if !missing.is_empty() {
      issues.push(format!("missing {}. Run `dxui add {}`", missing.join(", "), names.join(" ")));
    }
    let scripts = files.iter().any(|(_, target)| *target == SCRIPT_TARGET);
    // Cargo evaluates target expressions, including nested cfg(not(...)).
    let web = if scripts {
      Some(cargo_metadata(
        &root,
        &["--locked", "--offline", "--filter-platform", "wasm32-unknown-unknown"],
      )?)
    } else {
      None
    };
    check_dependencies(web.as_ref().unwrap_or(&metadata), scripts, &mut issues)?;
  }
  if issues.is_empty() {
    println!("setup is current");
    Ok(())
  } else {
    Err(issues.join("\n").into())
  }
}

fn check_dependencies(
  metadata: &Value,
  scripts: bool,
  issues: &mut Vec<String>,
) -> Result<(), Box<dyn Error>> {
  let deps = app_dependencies(metadata)?;
  let required = std::iter::once(&("dioxus", "dioxus = \"0.7\"", false))
    .chain(SCRIPT_CRATES.iter().filter(|_| scripts));
  for (name, line, web) in required {
    let import = name.replace('-', "_");
    let present = deps.iter().any(|dep| {
      dep["name"] == import
        && dep["dep_kinds"].as_array().is_some_and(|kinds| {
          kinds.iter().any(|kind| kind["kind"].is_null() && (*web || kind["target"].is_null()))
        })
    });
    if !present {
      let section = if *web {
        "[target.'cfg(target_arch = \"wasm32\")'.dependencies]"
      } else {
        "[dependencies]"
      };
      issues.push(format!(
        "missing {name} for copied components. Add `{line}` to Cargo.toml {section}"
      ));
    }
  }
  Ok(())
}
