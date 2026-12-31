//! Tailwind sources owned by explicit crate setup (RFC 0088).
use super::{app_path, crate_source_path, source_path};
use serde_json::Value;
use std::collections::BTreeSet;
use std::error::Error;
use std::fs;
use std::path::Path;

const BEGIN: &str = "/* dxui:begin */";
const END: &str = "/* dxui:end */";

pub(super) fn features<'a>(
  metadata: &'a Value,
  package: &Value,
) -> Result<Vec<&'a str>, Box<dyn Error>> {
  let nodes = metadata["resolve"]["nodes"].as_array().ok_or("missing Cargo resolve graph")?;
  let node =
    nodes.iter().find(|node| node["id"] == package["id"]).ok_or("unresolved dioxus-shadcn")?;
  let mut features = node["features"]
    .as_array()
    .ok_or("missing resolved features")?
    .iter()
    .filter_map(Value::as_str)
    .filter(|name| *name != "default")
    .collect::<Vec<_>>();
  features.sort_unstable();
  Ok(features)
}

// Only accept the flat module layout in 0.11–0.13. A new gate syntax must fail
// closed, since guessing here silently removes styles in consumers.
fn modules(
  lib: &str,
  features: &[&str],
  declared: &Value,
) -> Result<BTreeSet<String>, Box<dyn Error>> {
  let mut files = BTreeSet::new();
  let mut public = BTreeSet::new();
  let mut gate = String::new();
  for line in lib.lines().map(str::trim) {
    if line.starts_with("#[cfg(") {
      if !gate.is_empty() {
        return Err("stacked or incomplete module gate".into());
      }
      gate = line.to_string();
      continue;
    }
    if !gate.is_empty() && !gate.ends_with(")]") {
      gate.push_str(line);
      continue;
    }
    let guard = std::mem::take(&mut gate);
    let Some(name) = line
      .strip_prefix("pub mod ")
      .or_else(|| line.strip_prefix("mod "))
      .and_then(|name| name.strip_suffix(';'))
    else {
      continue;
    };
    if !name.bytes().all(|b| b.is_ascii_alphanumeric() || b == b'_') {
      return Err(format!("unsupported module `{name}`").into());
    }
    if name == "density" && guard.is_empty() {
      files.insert("density.rs".to_string());
      continue;
    }
    let condition = guard
      .strip_prefix("#[cfg(")
      .and_then(|s| s.strip_suffix(")]"))
      .ok_or_else(|| format!("unsupported gate on `{name}`"))?;
    if line.starts_with("pub ") {
      let feature = name.replace('_', "-");
      if condition != format!("feature = \"{feature}\"") {
        return Err(format!("unsupported public feature for `{name}`").into());
      }
      public.insert(feature);
    }
    let any = match condition.strip_prefix("any(").and_then(|s| s.strip_suffix(')')) {
      Some(clauses) => clauses,
      None if condition.contains(',') => return Err("unsupported module gate".into()),
      None => condition,
    };
    for clause in any.split(',') {
      let feature = clause
        .trim()
        .strip_prefix("feature = \"")
        .and_then(|s| s.strip_suffix('"'))
        .filter(|feature| declared.get(*feature).is_some())
        .ok_or("unknown module gate")?;
      if features.contains(&feature) {
        files.insert(format!("{name}.rs"));
      }
    }
  }
  if !gate.is_empty() {
    return Err("incomplete module gate".into());
  }
  let expected = declared
    .as_object()
    .ok_or("missing package features")?
    .keys()
    .filter(|key| *key != "default")
    .cloned()
    .collect();
  if !files.contains("density.rs")
    || public != expected
    || features.iter().any(|f| !public.contains(*f))
  {
    return Err("unsupported dioxus-shadcn module layout".into());
  }
  Ok(files)
}

pub(super) fn scoped(
  package: &Value,
  features: &[&str],
  source: &str,
) -> Result<String, Box<dyn Error>> {
  if !package["version"].as_str().is_some_and(|version| {
    ["0.11.", "0.12.", "0.13."].iter().any(|prefix| version.starts_with(prefix))
  }) {
    return Err(format!("unsupported dioxus-shadcn version {}", package["version"]).into());
  }
  if source.contains(['*', '?', '[', ']', '{', '}']) {
    return Err("library path contains a Tailwind glob character".into());
  }
  let manifest = Path::new(package["manifest_path"].as_str().ok_or("missing crate manifest")?);
  let dir = manifest.parent().ok_or("missing package directory")?;
  let lib = fs::read_to_string(app_path(dir, Path::new("src/lib.rs"))?)?;
  let files = modules(&lib, features, &package["features"])?;
  // A nested path dependency otherwise remains in the automatic app scan.
  let mut lines = format!("@source not \"{source}\";\n");
  for file in files {
    let path = app_path(dir, &Path::new("src").join(&file))?;
    if !path.is_file() {
      return Err(format!("missing {}", path.display()).into());
    }
    lines.push_str(&format!("@source \"{source}/{file}\";\n"));
  }
  Ok(lines)
}

pub(super) fn managed(css: &str) -> bool {
  css.contains("/* dxui:")
}

pub(super) fn is_scoped(css: &str) -> bool {
  css.split_once(BEGIN).is_some_and(|(_, rest)| rest.trim_start().starts_with("@source not "))
}

pub(super) fn update(css: &str, source: &str, lines: &str) -> Result<String, Box<dyn Error>> {
  let mut output = String::new();
  let mut inside = false;
  let mut replaced = false;
  let has_markers = managed(css);
  let block = format!("{BEGIN}\n{lines}{END}");
  let invalid = "damaged dxui scan markers or unexpected CSS inside them, review the region first";
  for (index, line) in css.split_inclusive('\n').enumerate() {
    match line.trim() {
      BEGIN if !inside && !replaced => inside = true,
      END if inside => {
        output.push_str(&block);
        if line.ends_with('\n') {
          output.push('\n');
        }
        inside = false;
        replaced = true;
      }
      value if managed(value) => return Err(invalid.into()),
      value if inside => {
        let directive = value.replacen("@source not ", "@source ", 1);
        if source_path(&directive).is_none() {
          return Err(invalid.into());
        }
      }
      value => {
        if crate_source_path(value).is_some() || source_path(value) == Some(source) {
          return Err(
            format!(
              "remove the unmarked library @source on CSS line {} before switching scans",
              index + 1
            )
            .into(),
          );
        }
        output.push_str(line);
        if !has_markers
          && !replaced
          && (value.starts_with("@import \"tailwindcss\"")
            || value.starts_with("@import 'tailwindcss'"))
        {
          if !line.ends_with('\n') {
            output.push('\n');
          }
          output.push_str(&block);
          output.push('\n');
          replaced = true;
        }
      }
    }
  }
  if inside || (has_markers && !replaced) {
    return Err(invalid.into());
  }
  if !replaced {
    output.insert_str(0, &format!("{block}\n"));
  }
  Ok(output)
}
