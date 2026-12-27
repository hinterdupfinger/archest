//! Language-independent architectural rule evaluators.

pub mod files;
pub mod functions;
pub mod layers;
pub mod properties;
pub mod slices;
pub mod types;

use std::collections::{BTreeMap, HashSet};

use archest_ir::RuleReport;

/// Generic per-item rule evaluator replicating `ruleBuilder` semantics consistently across all host SDKs.
pub fn evaluate_items<T, F>(items: &[T], is_not: bool, mut evaluate: F) -> Result<RuleReport, String>
where
  F: FnMut(&T) -> Result<Option<(bool, String, String)>, String>,
{
  if items.is_empty() {
    return Ok(RuleReport {
      pass: false,
      message: "No items matched the selector. The rule is vacuous.".to_string(),
    });
  }

  let mut violations = Vec::new();
  for item in items {
    let Some((passes, fail_msg, fail_not_msg)) = evaluate(item)? else {
      continue;
    };
    if is_not && passes {
      if !fail_not_msg.is_empty() {
        violations.push(fail_not_msg);
      }
    } else if !is_not && !passes && !fail_msg.is_empty() {
      violations.push(fail_msg);
    }
  }

  Ok(RuleReport {
    pass: violations.is_empty(),
    message: violations.join("\n"),
  })
}

/// Deterministic cycle finder over a `BTreeMap` adjacency list with canonical ring rotation.
pub fn find_deterministic_cycles<'a>(graph: &BTreeMap<&'a str, Vec<&'a str>>) -> Vec<Vec<String>> {
  let mut visited: HashSet<&str> = HashSet::with_capacity(graph.len());
  let mut active_stack: HashSet<&str> = HashSet::new();
  let mut seen_cycle_keys: HashSet<String> = HashSet::new();
  let mut cycles: Vec<Vec<String>> = Vec::new();

  for &start_node in graph.keys() {
    if !visited.contains(start_node) {
      let mut trail: Vec<&str> = Vec::new();
      collect_cycles_dfs(
        start_node,
        &mut trail,
        graph,
        &mut visited,
        &mut active_stack,
        &mut seen_cycle_keys,
        &mut cycles,
      );
    }
  }

  cycles
}

fn canonical_cycle_key(nodes: &[&str]) -> String {
  if nodes.is_empty() {
    return String::new();
  }
  let min_index = nodes
    .iter()
    .enumerate()
    .min_by_key(|(_, val)| *val)
    .map_or(0, |(idx, _)| idx);

  let mut rotated = Vec::with_capacity(nodes.len());
  rotated.extend_from_slice(&nodes[min_index..]);
  rotated.extend_from_slice(&nodes[..min_index]);
  rotated.join("->")
}

fn collect_cycles_dfs<'a>(
  node: &'a str,
  trail: &mut Vec<&'a str>,
  graph: &BTreeMap<&'a str, Vec<&'a str>>,
  visited: &mut HashSet<&'a str>,
  active_stack: &mut HashSet<&'a str>,
  seen_cycle_keys: &mut HashSet<String>,
  cycles: &mut Vec<Vec<String>>,
) {
  if active_stack.contains(node) {
    if let Some(start_idx) = trail.iter().position(|&item| item == node) {
      let ring = &trail[start_idx..];
      let cycle_key = canonical_cycle_key(ring);
      if seen_cycle_keys.insert(cycle_key) {
        let mut formatted: Vec<String> = ring.iter().map(|&item| item.to_string()).collect();
        formatted.push(node.to_string());
        cycles.push(formatted);
      }
    }
    return;
  }

  if visited.contains(node) {
    return;
  }

  visited.insert(node);
  active_stack.insert(node);
  trail.push(node);

  if let Some(neighbors) = graph.get(node) {
    for &neighbor in neighbors {
      collect_cycles_dfs(
        neighbor,
        trail,
        graph,
        visited,
        active_stack,
        seen_cycle_keys,
        cycles,
      );
    }
  }

  active_stack.remove(node);
  trail.pop();
}
