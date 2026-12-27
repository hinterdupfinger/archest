//! Cross-platform path matching and normalization utilities for Archest locators and rules.

use crate::pattern::PatternMatcher;

pub fn get_common_prefix<S: AsRef<str>>(paths: &[S]) -> String {
  if paths.is_empty() {
    return String::new();
  }
  let mut sorted: Vec<&str> = paths.iter().map(AsRef::as_ref).collect();
  sorted.sort_unstable();
  let first = sorted[0].as_bytes();
  let last = sorted[sorted.len() - 1].as_bytes();

  let mut idx = 0;
  let limit = first.len().min(last.len());
  while idx < limit && first[idx] == last[idx] {
    idx += 1;
  }

  let prefix = &sorted[0][..idx];
  match prefix.rfind(['/', '\\']) {
    Some(slash_pos) => prefix[..=slash_pos].to_string(),
    None => String::new(),
  }
}

/// Checks whether `file_path` resides in `target_folder`, respecting an optional `project_root`
/// so parent OS directories outside the repository never cause false matches.
pub fn is_file_in_folder(
  file_path: &str,
  project_root: Option<&str>,
  target_folder: &str,
) -> bool {
  if file_path.is_empty() || target_folder.is_empty() {
    return false;
  }

  let norm_path = file_path.replace('\\', "/");
  let norm_target = target_folder
    .replace('\\', "/")
    .trim_matches('/')
    .to_string();
  if norm_target.is_empty() {
    return false;
  }

  let scoped_path = if let Some(root) = project_root {
    let norm_root = root.replace('\\', "/");
    let trimmed_root = norm_root.trim_end_matches('/');
    if !trimmed_root.is_empty() && norm_path.starts_with(trimmed_root) {
      norm_path[trimmed_root.len()..].trim_start_matches('/')
    } else {
      norm_path.as_str()
    }
  } else {
    norm_path.as_str()
  };

  has_path_segment(scoped_path, &norm_target)
}

/// Checks whether `file_path` contains the contiguous directory segment sequence `target_folder`
/// (excluding the final filename segment unless `file_path` explicitly ends with `/` or equals `target_folder`).
pub fn has_path_segment(file_path: &str, target_folder: &str) -> bool {
  if file_path.is_empty() || target_folder.is_empty() {
    return false;
  }
  let norm_path = file_path.replace('\\', "/");
  let is_explicit_dir = norm_path.ends_with('/');
  let trimmed_path = norm_path.trim_matches('/');
  let norm_target = target_folder.replace('\\', "/");
  let norm_target = norm_target.trim_matches('/');
  if norm_target.is_empty() {
    return false;
  }
  if trimmed_path == norm_target {
    return true;
  }

  let segments: Vec<&str> = trimmed_path.split('/').filter(|s| !s.is_empty()).collect();
  let dir_segments = if is_explicit_dir {
    &segments[..]
  } else {
    &segments[..segments.len().saturating_sub(1)]
  };
  let target_segments: Vec<&str> = norm_target.split('/').filter(|s| !s.is_empty()).collect();
  if target_segments.is_empty() || dir_segments.len() < target_segments.len() {
    return false;
  }

  dir_segments
    .windows(target_segments.len())
    .any(|window| window == target_segments.as_slice())
}

/// Extracts the filename stem (without directory prefix and without final `.ext`).
pub fn file_basename_without_ext(file_path: &str) -> &str {
  let file_name = match file_path.rfind(['/', '\\']) {
    Some(pos) => &file_path[pos + 1..],
    None => file_path,
  };
  match file_name.rfind('.') {
    Some(dot_pos) if dot_pos > 0 => &file_name[..dot_pos],
    _ => file_name,
  }
}

/// Escapes regex metacharacters except `*`, replacing `*` with `([^/\\]+)` for slice patterns.
pub fn compile_slice_pattern(pattern: &str) -> Result<PatternMatcher, String> {
  let mut regex_str = String::with_capacity(pattern.len() + 16);
  for ch in pattern.chars() {
    if ch == '*' {
      regex_str.push_str(r"([^/\\]+)");
    } else if ".+?^${}()|[]\\".contains(ch) {
      regex_str.push('\\');
      regex_str.push(ch);
    } else {
      regex_str.push(ch);
    }
  }
  PatternMatcher::new(&regex_str)
}

/// Matches a file path against a layer folder pattern (supports both literal folder segments like
/// `"core/domain"` and regex alternations like `"(classes|files|functions)"`).
pub fn matches_layer_pattern(file_path: &str, layer_pattern: &str) -> bool {
  if file_path.is_empty() || layer_pattern.is_empty() {
    return false;
  }
  let norm_path = file_path.replace('\\', "/");
  let norm_pattern = layer_pattern.replace('\\', "/");
  let trimmed = norm_pattern.trim_matches('/');

  if has_path_segment(&norm_path, trimmed) {
    return true;
  }

  let has_regex_meta = trimmed
    .chars()
    .any(|ch| matches!(ch, '(' | ')' | '|' | '*' | '+' | '?' | '[' | ']' | '^' | '$'));
  if has_regex_meta {
    let wrapped = format!(r"(?:^|/)(?:{trimmed})(?:/|$)");
    if let Ok(matcher) = PatternMatcher::new(&wrapped) {
      return matcher.is_match(&norm_path);
    }
  }

  false
}
