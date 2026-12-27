//! Layered architecture rule evaluation.

use std::collections::BTreeMap;

use archest_ir::{FileNode, LayerConstraint, LayeredArchitectureSpec, RuleReport};

use crate::paths::matches_layer_pattern;

pub fn check_layered_architecture(
  files: &[FileNode],
  spec: &LayeredArchitectureSpec,
) -> Result<RuleReport, String> {
  let mut layer_map: BTreeMap<&str, &str> = BTreeMap::new();
  for layer_def in &spec.layers {
    layer_map.insert(layer_def.name.as_str(), layer_def.folder_pattern.as_str());
  }

  let mut violations = Vec::new();

  for constraint in &spec.constraints {
    match constraint {
      LayerConstraint::NotAccessedByAny { target_layer } => {
        let target_pattern = layer_map
          .get(target_layer.as_str())
          .copied()
          .ok_or_else(|| format!("Layer {target_layer} is not defined"))?;

        for file in files {
          if !matches_layer_pattern(&file.path, target_pattern) {
            let imports_target = file
              .dependencies
              .iter()
              .any(|dep| matches_layer_pattern(dep, target_pattern));
            if imports_target {
              violations.push(format!(
                "File {} accesses layer {target_layer} but it shouldn't.",
                file.path
              ));
            }
          }
        }
      }
      LayerConstraint::OnlyAccessedBy {
        target_layer,
        allowed_layers,
      } => {
        let target_pattern = layer_map
          .get(target_layer.as_str())
          .copied()
          .ok_or_else(|| format!("Layer {target_layer} is not defined"))?;

        let allowed_patterns: Vec<&str> = allowed_layers
          .iter()
          .filter_map(|name| layer_map.get(name.as_str()).copied())
          .collect();

        for file in files {
          let is_in_allowed = allowed_patterns
            .iter()
            .any(|pattern| matches_layer_pattern(&file.path, pattern));

          if !matches_layer_pattern(&file.path, target_pattern) && !is_in_allowed {
            let imports_target = file
              .dependencies
              .iter()
              .any(|dep| matches_layer_pattern(dep, target_pattern));
            if imports_target {
              violations.push(format!(
                "File {} accesses layer {target_layer} but only {} are allowed.",
                file.path,
                allowed_layers.join(", ")
              ));
            }
          }
        }
      }
    }
  }

  Ok(RuleReport {
    pass: violations.is_empty(),
    message: violations.join("\n"),
  })
}
