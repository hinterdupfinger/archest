//! Architectural rules operating on vertical slices (`LocatedSlices`).

use std::collections::{BTreeMap, BTreeSet};

use archest_ir::{Modifier, RuleReport};

use super::find_deterministic_cycles;
use crate::locators::LocatedSlices;

pub fn check_be_free_of_cycles(slices: &LocatedSlices<'_>, is_not: bool) -> RuleReport {
  if slices.slice_ids.is_empty() {
    return RuleReport {
      pass: false,
      message: "No slices matched the selector. The rule is vacuous.".to_string(),
    };
  }

  let mut edge_sets: BTreeMap<&str, BTreeSet<&str>> = BTreeMap::new();
  for slice_id in &slices.slice_ids {
    edge_sets.insert(slice_id.as_str(), BTreeSet::new());
  }

  for (slice_id, files) in &slices.slice_files {
    for sf in files {
      for dep in &sf.dependencies {
        if let Some(target_slice) = slices.matcher.capture_first(dep) {
          if target_slice != slice_id {
            if let Some(actual_key) = slices.slice_ids.get(target_slice) {
              if let Some(neighbors) = edge_sets.get_mut(slice_id.as_str()) {
                neighbors.insert(actual_key.as_str());
              }
            }
          }
        }
      }
    }
  }

  let graph: BTreeMap<&str, Vec<&str>> = edge_sets
    .into_iter()
    .map(|(k, set)| (k, set.into_iter().collect()))
    .collect();

  let cycles = find_deterministic_cycles(&graph);
  if is_not {
    let pass = !cycles.is_empty();
    let message = if pass {
      String::new()
    } else {
      "Expected cycles between slices but found none.".to_string()
    };
    RuleReport { pass, message }
  } else {
    let violations: Vec<String> = cycles
      .into_iter()
      .map(|cycle| format!("Cycle detected between slices: {}", cycle.join(" -> ")))
      .collect();
    RuleReport {
      pass: violations.is_empty(),
      message: violations.join("\n"),
    }
  }
}

pub fn check_have_max_distance_from_main_sequence(
  slices: &LocatedSlices<'_>,
  max: f64,
  is_not: bool,
) -> RuleReport {
  if slices.slice_ids.is_empty() {
    return RuleReport {
      pass: false,
      message: "No slices matched the selector. The rule is vacuous.".to_string(),
    };
  }

  let mut efferent_map: BTreeMap<&str, BTreeSet<&str>> = BTreeMap::new();
  let mut afferent_map: BTreeMap<&str, BTreeSet<&str>> = BTreeMap::new();

  for slice_id in &slices.slice_ids {
    efferent_map.insert(slice_id.as_str(), BTreeSet::new());
    afferent_map.insert(slice_id.as_str(), BTreeSet::new());
  }

  for (slice_id, files) in &slices.slice_files {
    for sf in files {
      for dep in &sf.dependencies {
        if let Some(target_slice) = slices.matcher.capture_first(dep) {
          if target_slice != slice_id {
            if let Some(actual_target) = slices.slice_ids.get(target_slice) {
              if let Some(eff) = efferent_map.get_mut(slice_id.as_str()) {
                eff.insert(actual_target.as_str());
              }
              if let Some(aff) = afferent_map.get_mut(actual_target.as_str()) {
                aff.insert(slice_id.as_str());
              }
            }
          }
        }
      }
    }
  }

  let mut violations = Vec::new();

  for slice_id in &slices.slice_ids {
    let ce = efferent_map
      .get(slice_id.as_str())
      .map_or(0, BTreeSet::len);
    let ca = afferent_map
      .get(slice_id.as_str())
      .map_or(0, BTreeSet::len);

    let mut abstract_count = 0usize;
    let mut total_type_count = 0usize;
    if let Some(files) = slices.slice_files.get(slice_id) {
      for sf in files {
        for ty in sf.types.iter().filter(|t| t.is_class_like) {
          total_type_count += 1;
          if ty.modifiers.contains(&Modifier::Abstract) {
            abstract_count += 1;
          }
        }
      }
    }

    let total_coupling = ce + ca;
    let instability = if total_coupling == 0 {
      0.0
    } else {
      (ce as f64) / (total_coupling as f64)
    };
    let abstractness = if total_type_count == 0 {
      0.0
    } else {
      (abstract_count as f64) / (total_type_count as f64)
    };

    let distance = (abstractness + instability - 1.0).abs();
    let exceeds = distance > max;

    if is_not && exceeds {
      violations.push(format!(
        "Slice {slice_id} has a Distance from the Main Sequence of {distance:.2}, which exceeds the maximum of {max}, but it shouldn't."
      ));
    } else if !is_not && exceeds {
      violations.push(format!(
        "Slice {slice_id} has a Distance from the Main Sequence of {distance:.2}, which exceeds the maximum of {max}."
      ));
    }
  }

  let pass = if is_not {
    !violations.is_empty()
  } else {
    violations.is_empty()
  };
  let message = if violations.is_empty() && is_not {
    "Expected some slices to exceed maximum distance from main sequence, but none did.".to_string()
  } else {
    violations.join("\n")
  };

  RuleReport { pass, message }
}
