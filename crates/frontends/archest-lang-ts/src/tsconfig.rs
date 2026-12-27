//! Native `tsconfig.json` parser (with JSONC + `extends`), file scanner, and `paths`/`baseUrl` resolver.

use std::collections::{BTreeMap, BTreeSet, HashSet};
use std::fs;
use std::path::{Component, Path, PathBuf};

use globset::{GlobBuilder, GlobSet, GlobSetBuilder};
use ignore::WalkBuilder;
use serde::Deserialize;

pub const TS_SUPPORTED_EXTENSIONS: [&str; 6] = ["ts", "tsx", "js", "jsx", "vue", "svelte"];

pub const TS_RESOLVE_SUFFIXES: [&str; 11] = [
  "",
  ".ts",
  ".tsx",
  ".js",
  ".jsx",
  ".vue",
  ".svelte",
  "/index.ts",
  "/index.tsx",
  "/index.js",
  "/index.jsx",
];

#[derive(Debug, Default, Clone)]
pub struct ResolvedTsConfig {
  pub config_dir: PathBuf,
  pub base_url_dir: Option<PathBuf>,
  pub paths: BTreeMap<String, Vec<String>>,
  pub out_dir: Option<String>,
  pub files: Option<Vec<String>>,
  pub include: Option<Vec<String>>,
  pub exclude: Option<Vec<String>>,
}

#[derive(Debug, Default, Deserialize)]
#[serde(rename_all = "camelCase")]
struct RawTsConfig {
  #[serde(default)]
  extends: Option<ExtendsField>,
  #[serde(default)]
  compiler_options: Option<RawCompilerOptions>,
  #[serde(default)]
  files: Option<Vec<String>>,
  #[serde(default)]
  include: Option<Vec<String>>,
  #[serde(default)]
  exclude: Option<Vec<String>>,
}

#[derive(Debug, Deserialize)]
#[serde(untagged)]
enum ExtendsField {
  Single(String),
  Multiple(Vec<String>),
}

#[derive(Debug, Default, Deserialize)]
#[serde(rename_all = "camelCase")]
struct RawCompilerOptions {
  #[serde(default)]
  base_url: Option<String>,
  #[serde(default)]
  paths: Option<BTreeMap<String, Vec<String>>>,
  #[serde(default)]
  out_dir: Option<String>,
}

/// Strips `//` line comments, `/* ... */` block comments, and trailing commas before `}` or `]`
/// while preserving string literals accurately.
pub fn strip_jsonc(input: &str) -> String {
  let bytes = input.as_bytes();
  let mut no_comments = Vec::with_capacity(bytes.len());
  let mut idx = 0;
  let mut in_string = false;

  while idx < bytes.len() {
    let ch = bytes[idx];
    if in_string {
      no_comments.push(ch);
      if ch == b'\\' && idx + 1 < bytes.len() {
        idx += 1;
        no_comments.push(bytes[idx]);
      } else if ch == b'"' {
        in_string = false;
      }
      idx += 1;
      continue;
    }

    if ch == b'"' {
      in_string = true;
      no_comments.push(ch);
      idx += 1;
      continue;
    }

    if ch == b'/' && idx + 1 < bytes.len() {
      if bytes[idx + 1] == b'/' {
        idx += 2;
        while idx < bytes.len() && bytes[idx] != b'\n' {
          idx += 1;
        }
        continue;
      }
      if bytes[idx + 1] == b'*' {
        idx += 2;
        while idx + 1 < bytes.len() && !(bytes[idx] == b'*' && bytes[idx + 1] == b'/') {
          if bytes[idx] == b'\n' {
            no_comments.push(b'\n');
          }
          idx += 1;
        }
        idx = (idx + 2).min(bytes.len());
        continue;
      }
    }

    no_comments.push(ch);
    idx += 1;
  }

  // Second pass: drop trailing commas outside strings when followed only by whitespace and `}` or `]`
  let mut cleaned = Vec::with_capacity(no_comments.len());
  let mut pos = 0;
  let mut str_mode = false;
  while pos < no_comments.len() {
    let ch = no_comments[pos];
    if str_mode {
      cleaned.push(ch);
      if ch == b'\\' && pos + 1 < no_comments.len() {
        pos += 1;
        cleaned.push(no_comments[pos]);
      } else if ch == b'"' {
        str_mode = false;
      }
      pos += 1;
      continue;
    }

    if ch == b'"' {
      str_mode = true;
      cleaned.push(ch);
      pos += 1;
      continue;
    }

    if ch == b',' {
      let mut lookahead = pos + 1;
      while lookahead < no_comments.len() && no_comments[lookahead].is_ascii_whitespace() {
        lookahead += 1;
      }
      if lookahead < no_comments.len()
        && (no_comments[lookahead] == b'}' || no_comments[lookahead] == b']')
      {
        pos += 1;
        continue;
      }
    }

    cleaned.push(ch);
    pos += 1;
  }

  String::from_utf8_lossy(&cleaned).into_owned()
}

pub fn normalize_lexical_path(path: &Path) -> PathBuf {
  let mut normalized = PathBuf::new();
  for component in path.components() {
    match component {
      Component::CurDir => {}
      Component::ParentDir => {
        normalized.pop();
      }
      other => normalized.push(other.as_os_str()),
    }
  }
  normalized
}

/// Walks upward from `start_dir` to locate `tsconfig.json` (or a custom config filename).
pub fn find_tsconfig(start_dir: &Path, config_name: &str) -> Option<PathBuf> {
  let mut current = normalize_lexical_path(start_dir);
  loop {
    let candidate = current.join(config_name);
    if candidate.is_file() {
      return Some(candidate);
    }
    if !current.pop() {
      return None;
    }
  }
}

pub fn load_tsconfig(config_path: &Path) -> Result<ResolvedTsConfig, String> {
  let mut visited = HashSet::new();
  load_tsconfig_recursive(config_path, &mut visited)
}

fn load_tsconfig_recursive(
  config_path: &Path,
  visited: &mut HashSet<PathBuf>,
) -> Result<ResolvedTsConfig, String> {
  let canonical = fs::canonicalize(config_path).unwrap_or_else(|_| normalize_lexical_path(config_path));
  if !visited.insert(canonical.clone()) {
    return Err(format!(
      "Circular tsconfig extends detected at {}",
      config_path.display()
    ));
  }

  let config_dir = canonical
    .parent()
    .map(Path::to_path_buf)
    .unwrap_or_else(|| PathBuf::from("."));

  let raw_content = fs::read_to_string(&canonical)
    .map_err(|err| format!("Failed to read {}: {err}", canonical.display()))?;
  let json_clean = strip_jsonc(&raw_content);
  let parsed: RawTsConfig = serde_json::from_str(&json_clean)
    .map_err(|err| format!("Failed to parse {}: {err}", canonical.display()))?;

  let mut merged = ResolvedTsConfig {
    config_dir: config_dir.clone(),
    ..Default::default()
  };

  if let Some(extends) = parsed.extends {
    let parents = match extends {
      ExtendsField::Single(item) => vec![item],
      ExtendsField::Multiple(items) => items,
    };
    for parent_spec in parents {
      if let Some(parent_path) = resolve_extends_path(&config_dir, &parent_spec) {
        if let Ok(parent_cfg) = load_tsconfig_recursive(&parent_path, visited) {
          merge_parent_into(&mut merged, parent_cfg, &config_dir);
        }
      }
    }
  }

  if let Some(co) = parsed.compiler_options {
    let current_base_dir = co
      .base_url
      .as_ref()
      .map(|base| normalize_lexical_path(&config_dir.join(base)));
    if current_base_dir.is_some() {
      merged.base_url_dir = current_base_dir;
    }
    if let Some(paths) = co.paths {
      // `paths` entries resolve relative to `baseUrl` if set, otherwise relative to the defining tsconfig directory
      let paths_anchor = merged
        .base_url_dir
        .clone()
        .unwrap_or_else(|| config_dir.clone());
      merged.base_url_dir.get_or_insert(paths_anchor);
      for (alias, targets) in paths {
        merged.paths.insert(alias, targets);
      }
    }
    if let Some(out_dir) = co.out_dir {
      merged.out_dir = Some(out_dir);
    }
  }

  if let Some(files) = parsed.files {
    merged.files = Some(files);
  }
  if let Some(include) = parsed.include {
    merged.include = Some(include);
  }
  if let Some(exclude) = parsed.exclude {
    merged.exclude = Some(exclude);
  }

  merged.config_dir = config_dir;
  Ok(merged)
}

fn merge_parent_into(target: &mut ResolvedTsConfig, parent: ResolvedTsConfig, child_dir: &Path) {
  if parent.base_url_dir.is_some() {
    target.base_url_dir = parent.base_url_dir;
  }
  for (k, v) in parent.paths {
    target.paths.insert(k, v);
  }
  if parent.out_dir.is_some() {
    target.out_dir = parent.out_dir;
  }
  // Rebase parent relative globs if parent lives in a different directory
  let rebase_glob = |pattern: String| -> String {
    if parent.config_dir == child_dir {
      return pattern;
    }
    let joined = normalize_lexical_path(&parent.config_dir.join(&pattern));
    if let Ok(rel) = joined.strip_prefix(child_dir) {
      rel.to_string_lossy().replace('\\', "/")
    } else {
      pattern
    }
  };
  if let Some(files) = parent.files {
    target.files = Some(files.into_iter().map(rebase_glob).collect());
  }
  if let Some(include) = parent.include {
    target.include = Some(include.into_iter().map(rebase_glob).collect());
  }
  if let Some(exclude) = parent.exclude {
    target.exclude = Some(exclude.into_iter().map(rebase_glob).collect());
  }
}

fn resolve_extends_path(config_dir: &Path, specifier: &str) -> Option<PathBuf> {
  if specifier.starts_with('.') || specifier.starts_with('/') {
    return resolve_json_candidate(&config_dir.join(specifier));
  }

  let mut dir = Some(config_dir);
  while let Some(curr) = dir {
    let nm_candidate = curr.join("node_modules").join(specifier);
    if let Some(found) = resolve_json_candidate(&nm_candidate) {
      return Some(found);
    }
    dir = curr.parent();
  }
  None
}

fn resolve_json_candidate(base: &Path) -> Option<PathBuf> {
  if base.is_file() {
    return Some(base.to_path_buf());
  }
  if base.is_dir() {
    let nested = base.join("tsconfig.json");
    if nested.is_file() {
      return Some(nested);
    }
  }
  let with_ext = PathBuf::from(format!("{}.json", base.display()));
  if with_ext.is_file() {
    return Some(with_ext);
  }
  None
}

/// Discovers all matching TypeScript/JavaScript/Vue/Svelte files for a `tsconfig.json`
/// with optional `include` and `exclude` overrides.
pub fn discover_tsconfig_files(
  config_path: &Path,
  include_override: Option<&[String]>,
  exclude_override: Option<&[String]>,
) -> Result<(PathBuf, Vec<String>), String> {
  let cfg = load_tsconfig(config_path)?;
  let project_dir = cfg.config_dir.clone();

  let effective_include: Vec<String> = if let Some(inc) = include_override {
    inc.to_vec()
  } else if let Some(inc) = cfg.include.clone() {
    inc
  } else if cfg.files.is_some() {
    Vec::new()
  } else {
    vec!["**/*".to_string()]
  };

  let mut effective_exclude: Vec<String> = if let Some(exc) = exclude_override {
    exc.to_vec()
  } else if let Some(exc) = cfg.exclude.clone() {
    exc
  } else {
    let mut defaults = vec![
      "node_modules".to_string(),
      "bower_components".to_string(),
      "jspm_packages".to_string(),
    ];
    if let Some(ref out_dir) = cfg.out_dir {
      defaults.push(out_dir.clone());
    }
    defaults
  };

  // Always exclude node_modules unless explicitly requested in include
  if !effective_include
    .iter()
    .any(|p| p.contains("node_modules"))
    && !effective_exclude
      .iter()
      .any(|p| p == "node_modules" || p == "**/node_modules/**")
  {
    effective_exclude.push("node_modules".to_string());
  }

  let include_matcher = build_ts_globset(&effective_include)?;
  let exclude_matcher = build_ts_globset(&effective_exclude)?;

  let mut matched_files = BTreeSet::new();

  // 1. Explicit `files` entries (when include_override is not replacing discovery)
  if include_override.is_none() {
    if let Some(ref explicit_files) = cfg.files {
      for rel in explicit_files {
        let candidate = normalize_lexical_path(&project_dir.join(rel));
        if candidate.is_file() {
          let rel_norm = rel.replace('\\', "/").trim_start_matches("./").to_string();
          if !exclude_matcher.is_match(&rel_norm) {
            matched_files.insert(candidate.to_string_lossy().to_string());
          }
        }
      }
    }
  }

  // 2. Directory scan matching `include` and not matching `exclude`
  if !effective_include.is_empty() {
    let walker = WalkBuilder::new(&project_dir)
      .hidden(false)
      .git_ignore(false)
      .git_global(false)
      .git_exclude(false)
      .filter_entry(|entry| {
        let name = entry.file_name().to_string_lossy();
        !matches!(name.as_ref(), ".git" | ".turbo" | "node_modules")
      })
      .build();

    for entry in walker.flatten() {
      if !entry.file_type().is_some_and(|ft| ft.is_file()) {
        continue;
      }
      let abs_path = entry.path();
      let file_name = abs_path
        .file_name()
        .unwrap_or_default()
        .to_string_lossy();
      if file_name.ends_with(".d.ts") {
        continue;
      }
      let ext = abs_path
        .extension()
        .unwrap_or_default()
        .to_string_lossy()
        .to_ascii_lowercase();
      if !TS_SUPPORTED_EXTENSIONS.contains(&ext.as_str()) {
        continue;
      }

      let Ok(rel_path) = abs_path.strip_prefix(&project_dir) else {
        continue;
      };
      let rel_str = rel_path.to_string_lossy().replace('\\', "/");

      if include_matcher.is_match(&rel_str) && !exclude_matcher.is_match(&rel_str) {
        matched_files.insert(abs_path.to_string_lossy().to_string());
      }
    }
  }

  Ok((project_dir, matched_files.into_iter().collect()))
}

fn build_ts_globset(patterns: &[String]) -> Result<GlobSet, String> {
  let mut builder = GlobSetBuilder::new();
  for raw in patterns {
    for expanded in expand_ts_glob(raw) {
      let glob = GlobBuilder::new(&expanded)
        .literal_separator(true)
        .build()
        .map_err(|err| format!("Invalid tsconfig glob '{raw}': {err}"))?;
      builder.add(glob);
    }
  }
  builder
    .build()
    .map_err(|err| format!("Failed to compile tsconfig globs: {err}"))
}

fn expand_ts_glob(raw: &str) -> Vec<String> {
  let mut norm = raw.replace('\\', "/");
  while let Some(stripped) = norm.strip_prefix("./") {
    norm = stripped.to_string();
  }
  norm = norm.trim_start_matches('/').trim_end_matches('/').to_string();
  if norm.is_empty() || norm == "." {
    return vec!["**/*".to_string(), "*".to_string()];
  }

  let has_wildcard = norm.contains('*') || norm.contains('?') || norm.contains('[');
  let mut variants = Vec::new();

  if !has_wildcard {
    // Could be an exact file ("src/testUtils.ts") OR a directory ("src", "dist", "node_modules")
    variants.push(norm.clone());
    variants.push(format!("{norm}/*"));
    variants.push(format!("{norm}/**/*"));
  } else {
    variants.push(norm.clone());
    // In TypeScript globs, `src/**/*` also matches direct children `src/index.ts`,
    // and `**/*.test.ts` also matches root-level `foo.test.ts`.
    if let Some(rest) = norm.strip_prefix("**/") {
      variants.push(rest.to_string());
    }
    if let Some(prefix) = norm.strip_suffix("/**/*") {
      variants.push(format!("{prefix}/*"));
    }
    if let Some(prefix) = norm.strip_suffix("/**") {
      variants.push(format!("{prefix}/*"));
      variants.push(format!("{prefix}/**/*"));
    }
  }

  variants
}

/// Resolves a TypeScript/JavaScript import specifier (relative, `paths` alias, or `baseUrl`)
/// against the set of known workspace files.
///
/// Returns `Some(resolved_project_file_path)` when the import targets an internal project file,
/// or `None` when the import is an external package dependency.
pub fn resolve_ts_specifier(
  importer_dir: &Path,
  raw_specifier: &str,
  known_paths: &HashSet<String>,
  tsconfig: Option<&ResolvedTsConfig>,
) -> Option<String> {
  // 1. Relative or absolute path import
  if raw_specifier.starts_with('.') || raw_specifier.starts_with('/') {
    let candidate_base = if raw_specifier.starts_with('.') {
      normalize_lexical_path(&importer_dir.join(raw_specifier))
    } else {
      PathBuf::from(raw_specifier)
    };
    if let Some(found) = match_known_file(&candidate_base, known_paths) {
      return Some(found);
    }
    // Keep legacy behavior for relative imports even when target file was excluded from parse set
    let fallback = append_default_ts_ext(&candidate_base);
    return Some(fallback);
  }

  // 2. tsconfig `paths` and `baseUrl` resolution
  if let Some(cfg) = tsconfig {
    let anchor = cfg.base_url_dir.as_deref().unwrap_or(&cfg.config_dir);

    for (pattern, targets) in &cfg.paths {
      if let Some(captured) = match_tsconfig_path_pattern(pattern, raw_specifier) {
        for target_template in targets {
          let substituted = target_template.replace('*', captured);
          let candidate = normalize_lexical_path(&anchor.join(substituted));
          if let Some(found) = match_known_file(&candidate, known_paths) {
            return Some(found);
          }
        }
      }
    }

    if let Some(ref base_url_dir) = cfg.base_url_dir {
      let candidate = normalize_lexical_path(&base_url_dir.join(raw_specifier));
      if let Some(found) = match_known_file(&candidate, known_paths) {
        return Some(found);
      }
    }
  }

  None
}

fn match_tsconfig_path_pattern<'a>(pattern: &str, specifier: &'a str) -> Option<&'a str> {
  if let Some((prefix, suffix)) = pattern.split_once('*') {
    if specifier.starts_with(prefix)
      && specifier.ends_with(suffix)
      && specifier.len() >= prefix.len() + suffix.len()
    {
      return Some(&specifier[prefix.len()..specifier.len() - suffix.len()]);
    }
    None
  } else if pattern == specifier {
    Some("")
  } else {
    None
  }
}

fn match_known_file(candidate_base: &Path, known_paths: &HashSet<String>) -> Option<String> {
  let base_str = candidate_base.to_string_lossy();
  if known_paths.contains(base_str.as_ref()) {
    return Some(base_str.into_owned());
  }

  // Support ESM `.js` / `.jsx` specifiers importing `.ts` / `.tsx` source files
  let stem = base_str
    .strip_suffix(".ts")
    .or_else(|| base_str.strip_suffix(".js"))
    .or_else(|| base_str.strip_suffix(".jsx"))
    .unwrap_or(base_str.as_ref());

  for suffix in TS_RESOLVE_SUFFIXES {
    let candidate = format!("{stem}{suffix}");
    if known_paths.contains(&candidate) {
      return Some(candidate);
    }
    let slash_alt = candidate.replace('\\', "/");
    if known_paths.contains(&slash_alt) {
      return Some(slash_alt);
    }
  }

  None
}

fn append_default_ts_ext(path: &Path) -> String {
  let s = path.to_string_lossy();
  let has_known = [".ts", ".tsx", ".js", ".jsx", ".vue", ".svelte"]
    .iter()
    .any(|ext| s.ends_with(ext));
  if has_known {
    s.into_owned()
  } else {
    format!("{s}.ts")
  }
}
