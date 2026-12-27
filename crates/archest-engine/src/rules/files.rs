//! Architectural rules operating on located `FileNode`s.

use std::collections::{BTreeMap, HashSet};

use archest_ir::{FileNode, Modifier, RuleReport};

use super::{evaluate_items, find_deterministic_cycles};
use crate::paths::has_path_segment;
use crate::pattern::PatternMatcher;

pub fn check_be_free_of_cycles(files: &[&FileNode], is_not: bool) -> RuleReport {
  if files.is_empty() {
    return RuleReport {
      pass: false,
      message: "No files matched the selector. The rule is vacuous.".to_string(),
    };
  }

  let targeted_set: HashSet<&str> = files.iter().map(|f| f.path.as_str()).collect();
  let mut graph: BTreeMap<&str, Vec<&str>> = BTreeMap::new();

  for file in files {
    let file_path = file.path.as_str();
    let neighbors: Vec<&str> = file
      .dependencies
      .iter()
      .map(String::as_str)
      .filter(|dep| *dep != file_path && targeted_set.contains(*dep))
      .collect();
    graph.insert(file_path, neighbors);
  }

  let cycles = find_deterministic_cycles(&graph);
  let mut violations = Vec::new();
  if is_not && cycles.is_empty() {
    violations.push("Expected cyclic dependencies, but found none.".to_string());
  } else if !is_not && !cycles.is_empty() {
    for cycle in cycles {
      violations.push(format!("Cycle detected: {}", cycle.join(" -> ")));
    }
  }

  RuleReport {
    pass: violations.is_empty(),
    message: violations.join("\n"),
  }
}

pub fn check_depend_on_files_in_folder(
  files: &[&FileNode],
  target_folder: &str,
  is_not: bool,
) -> RuleReport {
  if files.is_empty() {
    return RuleReport {
      pass: false,
      message: "No files matched the selector. The rule is vacuous.".to_string(),
    };
  }

  let mut violations = Vec::new();
  for file in files {
    let depends_on_target = file
      .dependencies
      .iter()
      .any(|dep_path| has_path_segment(dep_path, target_folder));

    if is_not && depends_on_target {
      violations.push(format!(
        "File {} depends on files in {target_folder}, but it shouldn't.",
        file.path
      ));
    } else if !is_not && !depends_on_target {
      violations.push(format!(
        "File {} does not depend on files in {target_folder}, but it should.",
        file.path
      ));
    }
  }

  RuleReport {
    pass: violations.is_empty(),
    message: violations.join("\n"),
  }
}

pub fn check_depend_on_external_module(
  files: &[&FileNode],
  module_pattern: &str,
  display_label: Option<&str>,
  is_not: bool,
) -> Result<RuleReport, String> {
  if files.is_empty() {
    return Ok(RuleReport {
      pass: false,
      message: "No files matched the selector. The rule is vacuous.".to_string(),
    });
  }

  let matcher = PatternMatcher::new(module_pattern)?;
  let shown = display_label.unwrap_or(module_pattern);
  let mut violations = Vec::new();

  for file in files {
    let depends = file
      .external_dependencies
      .iter()
      .any(|dep| matcher.is_match(dep));

    if is_not && depends {
      violations.push(format!(
        "{} incorrectly depends on external module '{shown}'",
        file.path
      ));
    } else if !is_not && !depends {
      violations.push(format!(
        "{} does not depend on external module '{shown}'",
        file.path
      ));
    }
  }

  Ok(RuleReport {
    pass: violations.is_empty(),
    message: violations.join("\n"),
  })
}

pub fn check_match_name_pattern(
  files: &[&FileNode],
  pattern: &str,
  display_label: Option<&str>,
  is_not: bool,
) -> Result<RuleReport, String> {
  let matcher = PatternMatcher::new(pattern)?;
  let shown = display_label.unwrap_or(pattern);

  evaluate_items(files, is_not, |file| {
    let passes = !file.path.is_empty() && matcher.is_match(&file.path);
    let desc = if file.path.is_empty() {
      "File Anonymous".to_string()
    } else {
      format!("File {}", file.path)
    };
    Ok(Some((
      passes,
      format!("{desc} does not match pattern {shown}, but it should."),
      format!("{desc} matches pattern {shown}, but it shouldn't."),
    )))
  })
}

pub fn check_have_max_cyclomatic_complexity(
  files: &[&FileNode],
  max: u32,
  is_not: bool,
) -> RuleReport {
  evaluate_items(files, is_not, |file| {
    let fn_sum: u32 = file
      .callables
      .iter()
      .map(|f| f.metrics.cyclomatic_complexity)
      .sum();
    let cls_sum: u32 = file
      .types
      .iter()
      .filter(|t| t.is_class_like)
      .map(|t| t.metrics.cyclomatic_complexity)
      .sum();
    let complexity = fn_sum + cls_sum;
    let exceeds = complexity > max;
    let desc = if file.path.is_empty() {
      "File Anonymous".to_string()
    } else {
      format!("File {}", file.path)
    };
    Ok(Some((
      !exceeds,
      format!("{desc} has a total cyclomatic complexity of {complexity}, which exceeds the maximum of {max}."),
      format!("{desc} has a total cyclomatic complexity of {complexity}, which exceeds the maximum of {max}, but it shouldn't."),
    )))
  })
  .unwrap_or_default()
}

pub fn check_have_min_maintainability_index(
  files: &[&FileNode],
  min: u32,
  is_not: bool,
) -> RuleReport {
  if files.is_empty() {
    return RuleReport {
      pass: false,
      message: "No files matched the selector. The rule is vacuous.".to_string(),
    };
  }

  evaluate_items(files, is_not, |file| {
    let mut sum: u64 = 0;
    let mut count: u64 = 0;
    for callable in &file.callables {
      sum += callable.metrics.maintainability_index as u64;
      count += 1;
    }
    for ty in file.types.iter().filter(|t| t.is_class_like) {
      sum += ty.metrics.maintainability_index as u64;
      count += 1;
    }
    let mi: f64 = if count > 0 {
      ((sum as f64) / (count as f64)).round()
    } else {
      100.0
    };
    let falls_below = mi < (min as f64);
    let desc = if file.path.is_empty() {
      "File Anonymous".to_string()
    } else {
      format!("File {}", file.path)
    };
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

pub fn check_have_max_exported_functions(
  files: &[&FileNode],
  max: u32,
  is_not: bool,
) -> RuleReport {
  if files.is_empty() {
    return RuleReport {
      pass: false,
      message: "No files matched the selector. The rule is vacuous.".to_string(),
    };
  }

  let mut violations = Vec::new();
  for file in files {
    let count = file
      .callables
      .iter()
      .filter(|f| f.modifiers.contains(&Modifier::Exported))
      .count() as u32;
    let exceeds = count > max;

    if is_not && exceeds {
      violations.push(format!(
        "File {} has {count} exported functions, which exceeds the maximum of {max}, but it shouldn't.",
        file.path
      ));
    } else if !is_not && exceeds {
      violations.push(format!(
        "File {} has {count} exported functions, which exceeds the maximum of {max}.",
        file.path
      ));
    }
  }

  let pass = if is_not {
    !violations.is_empty()
  } else {
    violations.is_empty()
  };
  let message = if violations.is_empty() && is_not {
    "Expected some files to exceed maximum exported functions, but none did.".to_string()
  } else {
    violations.join("\n")
  };

  RuleReport { pass, message }
}
