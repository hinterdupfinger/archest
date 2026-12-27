//! Language frontend plugin trait and shared Tree-Sitter / metric utilities.

use std::collections::HashSet;
use std::path::Path;

use archest_ir::{CodeMetrics, FileNode, SourceSpan};
use tree_sitter::Node;

/// An unresolved import or module reference extracted during single-file parsing (Phase 1).
#[derive(Debug, Clone)]
pub struct RawImport {
  pub specifier: String,
  pub is_type_only: bool,
  pub is_wildcard: bool,
}

/// Output of Phase 1 (single-file AST extraction) before cross-file linking.
#[derive(Debug, Default, Clone)]
pub struct ParsedFile {
  pub node: FileNode,
  pub raw_imports: Vec<RawImport>,
  pub tokens: HashSet<String>,
}

/// Optional workspace context passed to Phase 2 (`resolve_dependencies`).
#[derive(Debug, Default, Clone)]
pub struct ResolveContext<'a> {
  pub workspace_root: Option<&'a Path>,
  pub config_path: Option<&'a Path>,
}

/// Trait implemented by every language frontend in `crates/frontends/archest-lang-*`.
///
/// Adding a new language to Archest requires only implementing this trait in a dedicated
/// frontend crate and registering it with `archest-engine`.
pub trait LanguageFrontend: Send + Sync {
  /// Human-readable frontend identifier (e.g. `"typescript"`, `"jvm"`).
  fn id(&self) -> &'static str;

  /// File extensions (without leading dot, lowercase) handled by this frontend.
  fn extensions(&self) -> &'static [&'static str];

  /// Returns true if this frontend handles the given file extension.
  fn supports_extension(&self, ext: &str) -> bool {
    let lower = ext.to_ascii_lowercase();
    self.extensions().contains(&lower.as_str())
  }

  /// Phase 1: Parse a single source file's text into a language-neutral `ParsedFile`.
  fn parse_source(&self, path: &Path, source: &str) -> ParsedFile;

  /// Phase 2: Resolve cross-file imports across all parsed files in the workspace.
  fn resolve_dependencies(&self, files: &mut [ParsedFile], ctx: &ResolveContext<'_>);
}

/// Language-specific Tree-Sitter node kinds that contribute to McCabe Cyclomatic Complexity.
pub struct MetricRules {
  pub branch_node_kinds: &'static [&'static str],
  pub binary_expr_kinds: &'static [&'static str],
  pub short_circuit_operator_kinds: &'static [&'static str],
}

pub fn node_text<'a>(node: Node<'_>, source: &'a str) -> &'a str {
  &source[node.byte_range()]
}

pub fn node_span(node: Node<'_>) -> SourceSpan {
  let start = node.start_position();
  let end = node.end_position();
  SourceSpan {
    start_line: (start.row as u32) + 1,
    start_col: (start.column as u32) + 1,
    end_line: (end.row as u32) + 1,
    end_col: (end.column as u32) + 1,
  }
}

pub fn compute_metrics(node: Node<'_>, source: &str, rules: &MetricRules) -> CodeMetrics {
  let cyclomatic_complexity = calculate_complexity(node, rules);
  let maintainability_index = calculate_maintainability_index(node, source, cyclomatic_complexity);
  CodeMetrics {
    cyclomatic_complexity,
    maintainability_index,
  }
}

pub fn calculate_complexity(node: Node<'_>, rules: &MetricRules) -> u32 {
  let mut complexity = 1;
  let mut stack = vec![node];

  while let Some(current) = stack.pop() {
    let kind = current.kind();
    if rules.branch_node_kinds.contains(&kind) {
      complexity += 1;
    } else if rules.binary_expr_kinds.contains(&kind) {
      let mut op_cursor = current.walk();
      for child in current.children(&mut op_cursor) {
        if rules.short_circuit_operator_kinds.contains(&child.kind()) {
          complexity += 1;
        }
      }
    }

    let mut child_cursor = current.walk();
    for child in current.children(&mut child_cursor) {
      stack.push(child);
    }
  }

  complexity
}

pub fn calculate_maintainability_index(
  node: Node<'_>,
  source: &str,
  cyclomatic_complexity: u32,
) -> u32 {
  let complexity = cyclomatic_complexity as f64;
  let code_segment = &source[node.byte_range()];
  let line_count = code_segment.lines().count() as f64;

  let word_count = code_segment.split_whitespace().count() as f64;
  let unique_words: HashSet<&str> = code_segment.split_whitespace().collect();
  let vocabulary = unique_words.len() as f64;

  let volume = if vocabulary > 0.0 && word_count > 0.0 {
    word_count * vocabulary.log2()
  } else {
    1.0
  };

  let raw_index =
    171.0 - 5.2 * volume.ln().max(0.0) - 0.23 * complexity - 16.2 * line_count.ln().max(0.0);
  ((raw_index * 100.0) / 171.0).clamp(0.0, 100.0) as u32
}
