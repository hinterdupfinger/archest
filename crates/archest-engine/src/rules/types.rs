//! Architectural rules operating on located `TypeDecl`s (supports both `TypeLocator` and `ClassLocator`).

use std::collections::HashSet;

use archest_ir::RuleReport;

use super::evaluate_items;
use crate::locators::LocatedType;
use crate::paths::{file_basename_without_ext, has_path_segment};
use crate::pattern::PatternMatcher;

pub fn check_reside_in_folder(
  items: &[LocatedType<'_>],
  target_folder: &str,
  label: &str,
  is_not: bool,
) -> RuleReport {
  let mut violations = Vec::new();
  let anon_fallback = format!("Anonymous {label}");

  for item in items {
    let name = item.decl.name.as_deref().unwrap_or(&anon_fallback);
    let in_target = has_path_segment(item.file_path, target_folder);

    if is_not && in_target {
      violations.push(format!(
        "{label} {name} resides in {target_folder}, but it shouldn't."
      ));
    } else if !is_not && !in_target {
      violations.push(format!(
        "{label} {name} does not reside in {target_folder}, but it should."
      ));
    }
  }

  RuleReport {
    pass: violations.is_empty(),
    message: violations.join("\n"),
  }
}

pub fn check_have_modifier(
  items: &[LocatedType<'_>],
  modifier_str: &str,
  label: &str,
  is_not: bool,
) -> Result<RuleReport, String> {
  evaluate_items(items, is_not, |item| {
    let passes = item.decl.has_modifier_name(modifier_str)?;
    let name = item.decl.name.as_deref().unwrap_or("Anonymous");
    let desc = format!("{label} {name}");
    Ok(Some((
      passes,
      format!("{desc} does not have modifier {modifier_str}, but it should."),
      format!("{desc} has modifier {modifier_str}, but it shouldn't."),
    )))
  })
}

pub fn check_extend_type(
  items: &[LocatedType<'_>],
  base_name: &str,
  label: &str,
  is_not: bool,
) -> RuleReport {
  let mut violations = Vec::new();
  for item in items {
    let name = item.decl.name.as_deref().unwrap_or("Anonymous");
    let matches = item.decl.extends.iter().any(|ext| ext == base_name);

    if is_not && matches {
      violations.push(format!(
        "{label} {name} extends {base_name}, but it shouldn't."
      ));
    } else if !is_not && !matches {
      violations.push(format!(
        "{label} {name} does not extend {base_name}, but it should."
      ));
    }
  }

  RuleReport {
    pass: violations.is_empty(),
    message: violations.join("\n"),
  }
}

pub fn check_implement_interface(
  items: &[LocatedType<'_>],
  interface_name: &str,
  label: &str,
  is_not: bool,
) -> RuleReport {
  let mut violations = Vec::new();
  for item in items {
    let name = item.decl.name.as_deref().unwrap_or("Anonymous");
    let matches = item
      .decl
      .implements
      .iter()
      .any(|iface| iface == interface_name);

    if is_not && matches {
      violations.push(format!(
        "{label} {name} implements {interface_name}, but it shouldn't."
      ));
    } else if !is_not && !matches {
      violations.push(format!(
        "{label} {name} does not implement {interface_name}, but it should."
      ));
    }
  }

  RuleReport {
    pass: violations.is_empty(),
    message: violations.join("\n"),
  }
}

pub fn check_match_name_pattern(
  items: &[LocatedType<'_>],
  pattern: &str,
  display_label: Option<&str>,
  label: &str,
  is_not: bool,
) -> Result<RuleReport, String> {
  let matcher = PatternMatcher::new(pattern)?;
  let shown = display_label.unwrap_or(pattern);

  evaluate_items(items, is_not, |item| {
    let passes = item
      .decl
      .name
      .as_deref()
      .is_some_and(|name| matcher.is_match(name));
    let name = item.decl.name.as_deref().unwrap_or("Anonymous");
    let desc = format!("{label} {name}");
    Ok(Some((
      passes,
      format!("{desc} does not match pattern {shown}, but it should."),
      format!("{desc} matches pattern {shown}, but it shouldn't."),
    )))
  })
}

pub fn check_have_max_cyclomatic_complexity(
  items: &[LocatedType<'_>],
  max: u32,
  label: &str,
  is_not: bool,
) -> RuleReport {
  evaluate_items(items, is_not, |item| {
    let complexity = item.decl.metrics.cyclomatic_complexity;
    let exceeds = complexity > max;
    let name = item.decl.name.as_deref().unwrap_or("Anonymous");
    let desc = format!("{label} {name}");
    Ok(Some((
      !exceeds,
      format!("{desc} has a total cyclomatic complexity of {complexity}, which exceeds the maximum of {max}."),
      format!("{desc} has a total cyclomatic complexity of {complexity}, which exceeds the maximum of {max}, but it shouldn't."),
    )))
  })
  .unwrap_or_default()
}

pub fn check_have_name_matching_file_name(
  items: &[LocatedType<'_>],
  label: &str,
  is_not: bool,
) -> RuleReport {
  let files_with_top_level: HashSet<&str> = items
    .iter()
    .filter(|item| item.decl.is_top_level && !item.file_path.is_empty())
    .map(|item| item.file_path)
    .collect();

  evaluate_items(items, is_not, |item| {
    if item.file_path.is_empty() {
      return Ok(None);
    }
    // Nested inner classes/records inside a top-level enclosing type should not fail the outer file's name check
    if !item.decl.is_top_level && files_with_top_level.contains(item.file_path) {
      return Ok(None);
    }

    let basename = file_basename_without_ext(item.file_path);
    let name = item.decl.name.as_deref();
    let passes = name == Some(basename);
    let desc = format!("{label} {}", name.unwrap_or("Anonymous"));
    Ok(Some((
      passes,
      format!("{desc} does not have a name matching its filename {basename}, but it should."),
      format!("{desc} has a name matching its filename {basename}, but it shouldn't."),
    )))
  })
  .unwrap_or_default()
}
