//! TypeScript, JavaScript, Vue, and Svelte language frontend for Archest.

pub mod tsconfig;

use std::borrow::Cow;
use std::collections::HashSet;
use std::path::Path;

use archest_frontend_api::{
  compute_metrics, node_span, node_text, LanguageFrontend, MetricRules, ParsedFile, RawImport,
  ResolveContext,
};
use archest_ir::{
  CallableDecl, CallableKind, FieldDecl, FileNode, LanguageId, Modifier, TypeDecl, TypeKind,
  Visibility,
};
use tree_sitter::{Node, Parser};

use crate::tsconfig::{load_tsconfig, resolve_ts_specifier, TS_SUPPORTED_EXTENSIONS};

const HTML_LIKE_EXTENSIONS: [&str; 2] = ["vue", "svelte"];

const TS_METRIC_RULES: MetricRules = MetricRules {
  branch_node_kinds: &[
    "if_statement",
    "for_statement",
    "for_in_statement",
    "for_of_statement",
    "while_statement",
    "do_statement",
    "catch_clause",
    "switch_case",
    "switch_default",
    "ternary_expression",
  ],
  binary_expr_kinds: &["binary_expression"],
  short_circuit_operator_kinds: &["&&", "||", "??"],
};

#[derive(Debug, Default)]
pub struct TypeScriptFrontend;

impl LanguageFrontend for TypeScriptFrontend {
  fn id(&self) -> &'static str {
    "typescript"
  }

  fn extensions(&self) -> &'static [&'static str] {
    &TS_SUPPORTED_EXTENSIONS
  }

  fn parse_source(&self, path: &Path, source: &str) -> ParsedFile {
    let ext = path
      .extension()
      .unwrap_or_default()
      .to_string_lossy()
      .to_ascii_lowercase();

    let language = match ext.as_str() {
      "ts" | "tsx" => LanguageId::TypeScript,
      "js" | "jsx" => LanguageId::JavaScript,
      "vue" => LanguageId::Vue,
      "svelte" => LanguageId::Svelte,
      _ => LanguageId::TypeScript,
    };

    let mut parsed = ParsedFile {
      node: FileNode {
        path: path.to_string_lossy().to_string(),
        language,
        ..Default::default()
      },
      ..Default::default()
    };

    let is_html_like = HTML_LIKE_EXTENSIONS.contains(&ext.as_str());
    let script_content: Cow<'_, str> = if is_html_like {
      Cow::Owned(extract_html_script(source))
    } else {
      Cow::Borrowed(source)
    };

    parse_js_ts_ast(&script_content, &ext, &mut parsed);
    parsed
  }

  fn resolve_dependencies(&self, files: &mut [ParsedFile], ctx: &ResolveContext<'_>) {
    let known_paths: HashSet<String> = files.iter().map(|f| f.node.path.clone()).collect();
    let loaded_cfg = ctx.config_path.and_then(|p| load_tsconfig(p).ok());

    for parsed in files.iter_mut() {
      let ext = Path::new(&parsed.node.path)
        .extension()
        .unwrap_or_default()
        .to_string_lossy()
        .to_ascii_lowercase();
      if !TS_SUPPORTED_EXTENSIONS.contains(&ext.as_str()) {
        continue;
      }

      let importer_dir = Path::new(&parsed.node.path)
        .parent()
        .unwrap_or_else(|| Path::new("."));

      for raw in &parsed.raw_imports {
        match resolve_ts_specifier(
          importer_dir,
          &raw.specifier,
          &known_paths,
          loaded_cfg.as_ref(),
        ) {
          Some(internal_path) => {
            if raw.is_type_only {
              parsed.node.type_dependencies.push(internal_path);
            } else {
              parsed.node.dependencies.push(internal_path);
            }
          }
          None => {
            if raw.is_type_only {
              parsed
                .node
                .external_type_dependencies
                .push(raw.specifier.clone());
            } else {
              parsed
                .node
                .external_dependencies
                .push(raw.specifier.clone());
            }
          }
        }
      }
    }
  }
}

fn extract_html_script(content: &str) -> String {
  let mut html_parser = Parser::new();
  if html_parser
    .set_language(&tree_sitter_html::LANGUAGE.into())
    .is_err()
  {
    return String::new();
  }

  let Some(tree) = html_parser.parse(content, None) else {
    return String::new();
  };

  let root = tree.root_node();
  let mut cursor = root.walk();
  let mut combined_scripts = Vec::new();
  for child in root.children(&mut cursor) {
    if child.kind() == "script_element" {
      if let Some(raw_text) = child.child_by_field_name("text") {
        combined_scripts.push(node_text(raw_text, content));
        continue;
      }
      let mut inner_cursor = child.walk();
      for inner_child in child.children(&mut inner_cursor) {
        if inner_child.kind() == "raw_text" {
          combined_scripts.push(node_text(inner_child, content));
        }
      }
    }
  }
  combined_scripts.join("\n")
}

fn parse_js_ts_ast(source: &str, ext: &str, parsed: &mut ParsedFile) {
  let mut parser = Parser::new();
  let ts_lang = if ext == "tsx" || ext == "jsx" {
    tree_sitter_typescript::LANGUAGE_TSX.into()
  } else {
    tree_sitter_typescript::LANGUAGE_TYPESCRIPT.into()
  };
  if parser.set_language(&ts_lang).is_err() {
    return;
  }

  if let Some(tree) = parser.parse(source, None) {
    traverse_ts_node(tree.root_node(), source, parsed);
  }
}

fn traverse_ts_node(node: Node<'_>, source: &str, parsed: &mut ParsedFile) {
  let kind = node.kind();

  match kind {
    "class_declaration" | "abstract_class_declaration" | "class" => {
      if kind == "class"
        && node.parent().is_some_and(|parent| {
          matches!(
            parent.kind(),
            "class_declaration" | "abstract_class_declaration"
          )
        })
      {
        let mut cursor = node.walk();
        for child in node.children(&mut cursor) {
          traverse_ts_node(child, source, parsed);
        }
        return;
      }
      extract_ts_class(node, source, parsed);
    }
    "interface_declaration" => {
      extract_ts_non_class_type(node, source, TypeKind::Interface, parsed);
    }
    "enum_declaration" => {
      extract_ts_non_class_type(node, source, TypeKind::Enum, parsed);
    }
    "type_alias_declaration" => {
      extract_ts_non_class_type(node, source, TypeKind::TypeAlias, parsed);
    }
    "function_declaration" | "arrow_function" => {
      extract_ts_function(node, kind, source, parsed);
    }
    "import_statement" | "export_statement" => {
      extract_ts_import(node, source, parsed);
    }
    _ => {}
  }

  let mut cursor = node.walk();
  for child in node.children(&mut cursor) {
    traverse_ts_node(child, source, parsed);
  }
}

fn is_exported_decl(node: Node<'_>) -> (bool, bool, bool, Vec<String>, &str) {
  let mut exported = false;
  let mut is_default = false;
  let mut is_top_level = false;
  let mut parent_kind_str = "";

  if let Some(parent) = node.parent() {
    parent_kind_str = parent.kind();
    if parent_kind_str == "program" {
      is_top_level = true;
    } else if parent_kind_str == "export_statement" {
      exported = true;
      if parent.parent().is_some_and(|gp| gp.kind() == "program") {
        is_top_level = true;
      }
      let mut p_cursor = parent.walk();
      for sibling in parent.children(&mut p_cursor) {
        if sibling.kind() == "default" {
          is_default = true;
        }
      }
    }
  }

  (exported, is_default, is_top_level, Vec::new(), parent_kind_str)
}

fn extract_ts_decorator(decorator_node: Node<'_>, source: &str, out: &mut Vec<String>) {
  let mut cursor = decorator_node.walk();
  for child in decorator_node.children(&mut cursor) {
    if child.kind() == "identifier" {
      out.push(node_text(child, source).to_string());
    } else if child.kind() == "call_expression" {
      if let Some(func_node) = child.child_by_field_name("function") {
        out.push(node_text(func_node, source).to_string());
      } else {
        out.push(node_text(child, source).to_string());
      }
    }
  }
}

fn extract_ts_heritage(heritage_node: Node<'_>, source: &str, decl: &mut TypeDecl) {
  let mut cursor = heritage_node.walk();
  for clause in heritage_node.children(&mut cursor) {
    if clause.kind() == "extends_clause" || clause.kind() == "extends_type_clause" {
      let mut clause_cursor = clause.walk();
      for item in clause.children(&mut clause_cursor) {
        if matches!(item.kind(), "identifier" | "type_identifier") {
          decl.extends.push(node_text(item, source).to_string());
        } else if item.kind() == "generic_type" {
          if let Some(name_node) = item.child_by_field_name("name") {
            decl.extends.push(node_text(name_node, source).to_string());
          }
        }
      }
    } else if clause.kind() == "implements_clause" {
      let mut clause_cursor = clause.walk();
      for item in clause.children(&mut clause_cursor) {
        if matches!(item.kind(), "type_identifier" | "identifier") {
          decl.implements.push(node_text(item, source).to_string());
        } else if item.kind() == "generic_type" {
          if let Some(name_node) = item.child_by_field_name("name") {
            decl
              .implements
              .push(node_text(name_node, source).to_string());
          }
        }
      }
    }
  }
}

fn extract_ts_class_body(
  body_node: Node<'_>,
  source: &str,
  parent_name: Option<&str>,
  parsed: &mut ParsedFile,
) {
  let mut body_cursor = body_node.walk();
  for member in body_node.children(&mut body_cursor) {
    let member_kind = member.kind();
    if member_kind != "public_field_definition" && member_kind != "method_definition" {
      continue;
    }

    let mut member_cursor = member.walk();
    let mut is_readonly = false;
    let mut member_name = String::new();
    let mut is_async = false;
    let mut is_static = false;
    let mut is_abstract = false;
    let mut visibility = Visibility::Public;
    let mut has_explicit_return_type = false;

    for token in member.children(&mut member_cursor) {
      match token.kind() {
        "readonly" => is_readonly = true,
        "async" => is_async = true,
        "static" => is_static = true,
        "abstract" => is_abstract = true,
        "accessibility_modifier" => match node_text(token, source) {
          "private" => visibility = Visibility::Private,
          "protected" => visibility = Visibility::Protected,
          _ => visibility = Visibility::Public,
        },
        "type_annotation" => has_explicit_return_type = true,
        "property_identifier" => member_name = node_text(token, source).to_string(),
        _ => {}
      }
    }

    if member_name.is_empty() {
      continue;
    }

    if member_kind == "public_field_definition" {
      let mut modifiers = std::collections::BTreeSet::new();
      if is_readonly {
        modifiers.insert(Modifier::Readonly);
      }
      if is_static {
        modifiers.insert(Modifier::Static);
      }
      parsed.node.fields.push(FieldDecl {
        name: member_name,
        parent_type: parent_name.map(str::to_string),
        is_readonly,
        visibility,
        modifiers,
        annotations: Vec::new(),
        span: node_span(member),
      });
    } else {
      let mut modifiers = std::collections::BTreeSet::new();
      if is_async {
        modifiers.insert(Modifier::Async);
      }
      if is_static {
        modifiers.insert(Modifier::Static);
      }
      if is_abstract {
        modifiers.insert(Modifier::Abstract);
      }
      let kind = if member_name == "constructor" {
        CallableKind::Constructor
      } else {
        CallableKind::Method
      };
      parsed.node.callables.push(CallableDecl {
        name: Some(member_name),
        kind,
        parent_type: parent_name.map(str::to_string),
        is_top_level: false,
        visibility,
        modifiers,
        annotations: Vec::new(),
        has_explicit_return_type,
        metrics: compute_metrics(member, source, &TS_METRIC_RULES),
        span: node_span(member),
      });
    }
  }
}

fn extract_ts_class(node: Node<'_>, source: &str, parsed: &mut ParsedFile) {
  let (is_exported, parent_default, is_top_level, _, _) = is_exported_decl(node);

  let mut decl = TypeDecl {
    kind: TypeKind::Class,
    is_class_like: true,
    is_top_level,
    visibility: if is_exported {
      Visibility::Public
    } else {
      Visibility::Private
    },
    span: node_span(node),
    ..Default::default()
  };

  if is_exported {
    decl.modifiers.insert(Modifier::Exported);
  }
  if parent_default {
    decl.modifiers.insert(Modifier::Default);
  }
  if node.kind() == "abstract_class_declaration" {
    decl.modifiers.insert(Modifier::Abstract);
  }

  if let Some(parent) = node.parent() {
    if parent.kind() == "export_statement" {
      let mut parent_cursor = parent.walk();
      for sibling in parent.children(&mut parent_cursor) {
        if sibling.kind() == "decorator" {
          extract_ts_decorator(sibling, source, &mut decl.annotations);
        }
      }
    }
  }

  let mut body_node_opt = None;
  let mut cursor = node.walk();
  for child in node.children(&mut cursor) {
    match child.kind() {
      "default" => {
        decl.modifiers.insert(Modifier::Default);
      }
      "abstract" => {
        decl.modifiers.insert(Modifier::Abstract);
      }
      "type_identifier" | "identifier" => {
        decl.name = Some(node_text(child, source).to_string());
      }
      "class_heritage" => extract_ts_heritage(child, source, &mut decl),
      "decorator" => extract_ts_decorator(child, source, &mut decl.annotations),
      "class_body" => body_node_opt = Some(child),
      _ => {}
    }
  }

  if let Some(body) = body_node_opt {
    extract_ts_class_body(body, source, decl.name.as_deref(), parsed);
  }

  decl.metrics = compute_metrics(node, source, &TS_METRIC_RULES);
  parsed.node.types.push(decl);
}

fn extract_ts_non_class_type(
  node: Node<'_>,
  source: &str,
  kind: TypeKind,
  parsed: &mut ParsedFile,
) {
  let (is_exported, parent_default, is_top_level, _, _) = is_exported_decl(node);

  let mut decl = TypeDecl {
    kind,
    is_class_like: false,
    is_top_level,
    visibility: if is_exported {
      Visibility::Public
    } else {
      Visibility::Private
    },
    span: node_span(node),
    metrics: compute_metrics(node, source, &TS_METRIC_RULES),
    ..Default::default()
  };

  if is_exported {
    decl.modifiers.insert(Modifier::Exported);
  }
  if parent_default {
    decl.modifiers.insert(Modifier::Default);
  }

  let mut cursor = node.walk();
  for child in node.children(&mut cursor) {
    match child.kind() {
      "type_identifier" | "identifier" => {
        if decl.name.is_none() {
          decl.name = Some(node_text(child, source).to_string());
        }
      }
      "extends_type_clause" | "extends_clause" => {
        let mut ext_cursor = child.walk();
        for item in child.children(&mut ext_cursor) {
          if matches!(item.kind(), "type_identifier" | "identifier") {
            decl.extends.push(node_text(item, source).to_string());
          } else if item.kind() == "generic_type" {
            if let Some(name_node) = item.child_by_field_name("name") {
              decl.extends.push(node_text(name_node, source).to_string());
            }
          }
        }
      }
      "interface_body" | "object_type" => {
        extract_ts_interface_properties(child, source, decl.name.as_deref(), parsed);
      }
      _ => {}
    }
  }

  parsed.node.types.push(decl);
}

fn extract_ts_interface_properties(
  body: Node<'_>,
  source: &str,
  parent_name: Option<&str>,
  parsed: &mut ParsedFile,
) {
  let mut cursor = body.walk();
  for member in body.children(&mut cursor) {
    if member.kind() == "property_signature" {
      let mut m_cursor = member.walk();
      let mut is_readonly = false;
      let mut prop_name = String::new();
      for child in member.children(&mut m_cursor) {
        match child.kind() {
          "readonly" => is_readonly = true,
          "property_identifier" => prop_name = node_text(child, source).to_string(),
          _ => {}
        }
      }
      if !prop_name.is_empty() {
        let mut modifiers = std::collections::BTreeSet::new();
        if is_readonly {
          modifiers.insert(Modifier::Readonly);
        }
        parsed.node.fields.push(FieldDecl {
          name: prop_name,
          parent_type: parent_name.map(str::to_string),
          is_readonly,
          visibility: Visibility::Public,
          modifiers,
          annotations: Vec::new(),
          span: node_span(member),
        });
      }
    }
  }
}

fn extract_ts_function(node: Node<'_>, kind: &str, source: &str, parsed: &mut ParsedFile) {
  let mut func_decl = CallableDecl {
    kind: CallableKind::Function,
    span: node_span(node),
    ..Default::default()
  };

  let mut is_exported = false;
  let mut is_default = false;

  if let Some(parent) = node.parent() {
    let parent_kind = parent.kind();
    if parent_kind == "export_statement" {
      is_exported = true;
      if parent.parent().is_some_and(|gp| gp.kind() == "program") {
        func_decl.is_top_level = true;
      }
      let mut p_cursor = parent.walk();
      for sibling in parent.children(&mut p_cursor) {
        if sibling.kind() == "default" {
          is_default = true;
        }
      }
    } else if parent_kind == "program" {
      func_decl.is_top_level = true;
    } else if parent_kind == "variable_declarator" {
      // Handle `export const foo = () => {}` and `const foo = (): ReturnType => {}`
      if let Some(name_node) = parent.child_by_field_name("name") {
        if matches!(name_node.kind(), "identifier" | "property_identifier") {
          func_decl.name = Some(node_text(name_node, source).to_string());
        }
      }
      if parent.child_by_field_name("type").is_some() {
        func_decl.has_explicit_return_type = true;
      }
      if let Some(decl_node) = parent.parent() {
        let decl_kind = decl_node.kind();
        if matches!(decl_kind, "lexical_declaration" | "variable_declaration") {
          if let Some(grand) = decl_node.parent() {
            if grand.kind() == "program" {
              func_decl.is_top_level = true;
            } else if grand.kind() == "export_statement" {
              is_exported = true;
              if grand.parent().is_some_and(|ggp| ggp.kind() == "program") {
                func_decl.is_top_level = true;
              }
            }
          }
        }
      }
    }
  }

  if is_exported {
    func_decl.modifiers.insert(Modifier::Exported);
    func_decl.visibility = Visibility::Public;
  }
  if is_default {
    func_decl.modifiers.insert(Modifier::Default);
  }

  let mut cursor = node.walk();
  for child in node.children(&mut cursor) {
    match child.kind() {
      "async" => {
        func_decl.modifiers.insert(Modifier::Async);
      }
      "identifier" | "property_identifier" if func_decl.name.is_none() => {
        func_decl.name = Some(node_text(child, source).to_string());
      }
      _ => {}
    }
  }

  if matches!(kind, "function_declaration" | "arrow_function") {
    if node.child_by_field_name("return_type").is_some() {
      func_decl.has_explicit_return_type = true;
    } else if let Some(params) = node.child_by_field_name("parameters") {
      if params
        .next_sibling()
        .is_some_and(|sibling| sibling.kind() == "type_annotation")
      {
        func_decl.has_explicit_return_type = true;
      }
    }
  }

  func_decl.metrics = compute_metrics(node, source, &TS_METRIC_RULES);
  parsed.node.callables.push(func_decl);
}

fn extract_ts_import(node: Node<'_>, source: &str, parsed: &mut ParsedFile) {
  let Some(source_node) = node.child_by_field_name("source") else {
    return;
  };

  let raw_specifier = node_text(source_node, source)
    .trim_matches(|ch| ch == '"' || ch == '\'' || ch == '`')
    .to_string();
  if raw_specifier.is_empty() {
    return;
  }

  let mut cursor = node.walk();
  let is_type_only = node
    .children(&mut cursor)
    .any(|child| child.kind() == "type");

  parsed.raw_imports.push(RawImport {
    specifier: raw_specifier,
    is_type_only,
    is_wildcard: false,
  });
}

#[cfg(test)]
mod tests {
  use super::*;
  use crate::tsconfig::strip_jsonc;

  #[test]
  fn strips_comments_and_trailing_commas_in_jsonc() {
    let raw = r#"{
      // single line comment
      "compilerOptions": {
        "baseUrl": ".", /* inline comment */
        "paths": {
          "@domain/*": ["src/domain/*",],
        },
      },
      "include": ["src",],
    }"#;
    let stripped = strip_jsonc(raw);
    let val: serde_json::Value = serde_json::from_str(&stripped).expect("valid json");
    assert_eq!(val["compilerOptions"]["baseUrl"], ".");
  }

  #[test]
  fn extracts_classes_interfaces_enums_and_arrow_functions() {
    let fe = TypeScriptFrontend;
    let code = r#"
      export interface OrderRepository {
        readonly repoName: string;
      }
      export enum OrderStatus { Pending, Paid }
      export type OrderId = string;
      @Injectable()
      export abstract class BaseOrderService implements OrderRepository {
        readonly repoName: string = 'orders';
      }
      export const createOrder = async (id: OrderId): Promise<void> => {};
    "#;
    let parsed = fe.parse_source(Path::new("src/domain/order.ts"), code);
    assert_eq!(parsed.node.types.len(), 4);
    assert_eq!(parsed.node.types[0].kind, TypeKind::Interface);
    assert_eq!(parsed.node.types[0].name.as_deref(), Some("OrderRepository"));
    assert_eq!(parsed.node.types[1].kind, TypeKind::Enum);
    assert_eq!(parsed.node.types[2].kind, TypeKind::TypeAlias);
    assert_eq!(parsed.node.types[3].kind, TypeKind::Class);
    assert!(parsed.node.types[3].has_annotation("Injectable"));

    assert_eq!(parsed.node.callables.len(), 1);
    assert_eq!(parsed.node.callables[0].name.as_deref(), Some("createOrder"));
    assert!(parsed.node.callables[0].is_top_level);
    assert!(parsed.node.callables[0].has_explicit_return_type);
    assert!(parsed.node.callables[0].modifiers.contains(&Modifier::Exported));
    assert!(parsed.node.callables[0].modifiers.contains(&Modifier::Async));
  }
}
