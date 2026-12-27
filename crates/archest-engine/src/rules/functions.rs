//! Architectural rules operating on located `CallableDecl`s.

use archest_ir::RuleReport;

use super::evaluate_items;
use crate::locators::LocatedCallable;
use crate::paths::file_basename_without_ext;
use crate::pattern::PatternMatcher;

pub fn check_have_modifier(
  items: &[LocatedCallable<'_>],
  modifier_str: &str,
  is_not: bool,
) -> Result<RuleReport, String> {
  evaluate_items(items, is_not, |item| {
    let passes = item.decl.has_modifier_name(modifier_str)?;
    let name = item.decl.name.as_deref().unwrap_or("Anonymous");
    let desc = format!("Function {name}");
    Ok(Some((
      passes,
      format!("{desc} does not have modifier {modifier_str}, but it should."),
      format!("{desc} has modifier {modifier_str}, but it shouldn't."),
    )))
  })
}

pub fn check_have_explicit_return_type(
  items: &[LocatedCallable<'_>],
  is_not: bool,
) -> RuleReport {
  let mut violations = Vec::new();
  for item in items {
    let name = item.decl.name.as_deref().unwrap_or("Anonymous Function");
    let has_type = item.decl.has_explicit_return_type;

    if is_not && has_type {
      violations.push(format!(
        "Function {name} has an explicit return type, but it shouldn't."
      ));
    } else if !is_not && !has_type {
      violations.push(format!(
        "Function {name} does not have an explicit return type, but it should."
      ));
    }
  }

  RuleReport {
    pass: violations.is_empty(),
    message: violations.join("\n"),
  }
}

pub fn check_match_name_pattern(
  items: &[LocatedCallable<'_>],
  pattern: &str,
  display_label: Option<&str>,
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
    let desc = format!("Function {name}");
    Ok(Some((
      passes,
      format!("{desc} does not match pattern {shown}, but it should."),
      format!("{desc} matches pattern {shown}, but it shouldn't."),
    )))
  })
}

pub fn check_have_max_cyclomatic_complexity(
  items: &[LocatedCallable<'_>],
  max: u32,
  is_not: bool,
) -> RuleReport {
  evaluate_items(items, is_not, |item| {
    let complexity = item.decl.metrics.cyclomatic_complexity;
    let exceeds = complexity > max;
    let name = item.decl.name.as_deref().unwrap_or("Anonymous");
    let desc = format!("Function {name}");
    Ok(Some((
      !exceeds,
      format!("{desc} has a total cyclomatic complexity of {complexity}, which exceeds the maximum of {max}."),
      format!("{desc} has a total cyclomatic complexity of {complexity}, which exceeds the maximum of {max}, but it shouldn't."),
    )))
  })
  .unwrap_or_default()
}

pub fn check_have_min_maintainability_index(
  items: &[LocatedCallable<'_>],
  min: u32,
  is_not: bool,
) -> RuleReport {
  evaluate_items(items, is_not, |item| {
    let mi = item.decl.metrics.maintainability_index as f64;
    let falls_below = mi < (min as f64);
    let name = item.decl.name.as_deref().unwrap_or("Anonymous");
    let desc = format!("Function {name}");
    Ok(Some((
      !falls_below,
      format!(
        "{desc} has a maintainability index of {mi:.2}, which falls below the minimum of {min}."
      ),
      format!(
        "{desc} has a maintainability index of {mi:.2}, which falls below the minimum of {min}, but it shouldn't."
      ),
    )))
  })
  .unwrap_or_default()
}

pub fn check_have_name_matching_file_name(
  items: &[LocatedCallable<'_>],
  is_not: bool,
) -> RuleReport {
  evaluate_items(items, is_not, |item| {
    if item.file_path.is_empty() {
      return Ok(None);
    }
    let basename = file_basename_without_ext(item.file_path);
    let name = item.decl.name.as_deref();
    let passes = name == Some(basename);
    let desc = format!("Function {}", name.unwrap_or("Anonymous"));
    Ok(Some((
      passes,
      format!("{desc} does not have a name matching its filename {basename}, but it should."),
      format!("{desc} has a name matching its filename {basename}, but it shouldn't."),
    )))
  })
  .unwrap_or_default()
}
