//! Java and Kotlin language frontend for Archest.

use std::collections::{HashMap, HashSet};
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

pub const JVM_SUPPORTED_EXTENSIONS: [&str; 2] = ["java", "kt"];

const JVM_METRIC_RULES: MetricRules = MetricRules {
  branch_node_kinds: &[
    "if_statement",
    "if_expression",
    "for_statement",
    "enhanced_for_statement",
    "while_statement",
    "do_statement",
    "do_while_statement",
    "catch_clause",
    "catch_block",
    "switch_label",
    "when_entry",
    "ternary_expression",
  ],
  binary_expr_kinds: &[
    "binary_expression",
    "conjunction_expression",
    "disjunction_expression",
    "elvis_expression",
  ],
  short_circuit_operator_kinds: &["&&", "||", "amp_amp", "bar_bar", "?:", "elvis"],
};

#[derive(Debug, Default)]
pub struct JvmFrontend;

impl LanguageFrontend for JvmFrontend {
  fn id(&self) -> &'static str {
    "jvm"
  }

  fn extensions(&self) -> &'static [&'static str] {
    &JVM_SUPPORTED_EXTENSIONS
  }

  fn parse_source(&self, path: &Path, source: &str) -> ParsedFile {
    let ext = path
      .extension()
      .unwrap_or_default()
      .to_string_lossy()
      .to_ascii_lowercase();

    let language = if ext == "kt" {
      LanguageId::Kotlin
    } else {
      LanguageId::Java
    };

    let mut parsed = ParsedFile {
      node: FileNode {
        path: path.to_string_lossy().to_string(),
        language,
        ..Default::default()
      },
      ..Default::default()
    };

    collect_jvm_tokens(source, &mut parsed.tokens);

    let mut parser = Parser::new();
    let ts_lang = if ext == "java" {
      tree_sitter_java::LANGUAGE.into()
    } else {
      tree_sitter_kotlin_ng::LANGUAGE.into()
    };
    if parser.set_language(&ts_lang).is_err() {
      return parsed;
    }

    if let Some(tree) = parser.parse(source, None) {
      traverse_jvm_node(tree.root_node(), source, &ext, None, &mut parsed);
    }

    parsed
  }

  fn resolve_dependencies(&self, files: &mut [ParsedFile], _ctx: &ResolveContext<'_>) {
    let mut class_to_file_map: HashMap<String, String> = HashMap::new();
    let mut package_to_classes_map: HashMap<String, Vec<(String, String)>> = HashMap::new();

    for parsed in files.iter() {
      let ext = Path::new(&parsed.node.path)
        .extension()
        .unwrap_or_default()
        .to_string_lossy()
        .to_ascii_lowercase();
      if !JVM_SUPPORTED_EXTENSIONS.contains(&ext.as_str()) {
        continue;
      }

      let pkg_prefix = parsed.node.namespace.as_deref().unwrap_or("");
      for decl in &parsed.node.types {
        let Some(ref type_name) = decl.name else {
          continue;
        };
        let fqcn = if pkg_prefix.is_empty() {
          type_name.clone()
        } else {
          format!("{pkg_prefix}.{type_name}")
        };
        class_to_file_map.insert(fqcn, parsed.node.path.clone());
        package_to_classes_map
          .entry(pkg_prefix.to_string())
          .or_default()
          .push((type_name.clone(), parsed.node.path.clone()));
      }
    }

    for parsed in files.iter_mut() {
      let ext = Path::new(&parsed.node.path)
        .extension()
        .unwrap_or_default()
        .to_string_lossy()
        .to_ascii_lowercase();
      if !JVM_SUPPORTED_EXTENSIONS.contains(&ext.as_str()) {
        continue;
      }

      let current_pkg = parsed.node.namespace.as_deref().unwrap_or("");

      for import in &parsed.raw_imports {
        if import.is_wildcard {
          if let Some(classes) = package_to_classes_map.get(&import.specifier) {
            for (_, target_path) in classes {
              if target_path != &parsed.node.path {
                parsed.node.dependencies.push(target_path.clone());
              }
            }
          } else {
            parsed
              .node
              .external_dependencies
              .push(format!("{}.*", import.specifier));
          }
        } else if let Some(target_path) = class_to_file_map.get(&import.specifier) {
          if target_path != &parsed.node.path {
            parsed.node.dependencies.push(target_path.clone());
          }
        } else {
          parsed
            .node
            .external_dependencies
            .push(import.specifier.clone());
        }
      }

      if !current_pkg.is_empty() {
        if let Some(classes) = package_to_classes_map.get(current_pkg) {
          for (class_name, target_path) in classes {
            if target_path != &parsed.node.path && parsed.tokens.contains(class_name) {
              parsed.node.dependencies.push(target_path.clone());
            }
          }
        }
      }

      let dep_set: std::collections::BTreeSet<String> = parsed.node.dependencies.drain(..).collect();
      parsed.node.dependencies = dep_set.into_iter().collect();

      let ext_dep_set: std::collections::BTreeSet<String> =
        parsed.node.external_dependencies.drain(..).collect();
      parsed.node.external_dependencies = ext_dep_set.into_iter().collect();
    }
  }
}

fn collect_jvm_tokens(content: &str, tokens: &mut HashSet<String>) {
  for word in content.split(|ch: char| !ch.is_alphanumeric() && ch != '_') {
    if !word.is_empty() {
      tokens.insert(word.to_string());
    }
  }
}

fn find_child_by_field_or_kind<'a>(
  node: Node<'a>,
  field: &str,
  fallback_kinds: &[&str],
) -> Option<Node<'a>> {
  if let Some(found) = node.child_by_field_name(field) {
    return Some(found);
  }
  let mut cursor = node.walk();
  let matched = node
    .children(&mut cursor)
    .find(|child| fallback_kinds.contains(&child.kind()));
  matched
}

fn traverse_jvm_node(
  node: Node<'_>,
  source: &str,
  ext: &str,
  enclosing_type: Option<&str>,
  parsed: &mut ParsedFile,
) {
  let kind = node.kind();

  if (ext == "java" && kind == "package_declaration") || (ext == "kt" && kind == "package_header") {
    let mut cursor = node.walk();
    for child in node.children(&mut cursor) {
      if matches!(
        child.kind(),
        "scoped_identifier" | "qualified_identifier" | "identifier" | "simple_identifier"
      ) {
        parsed.node.namespace = Some(node_text(child, source).to_string());
      }
    }
  }

  if (ext == "java" && kind == "import_declaration")
    || (ext == "kt" && matches!(kind, "import" | "import_header"))
  {
    extract_jvm_import(node, source, parsed);
  }

  let type_kind_opt = match kind {
    "class_declaration" => Some(detect_kotlin_or_java_class_kind(node, source, ext)),
    "interface_declaration" => Some(TypeKind::Interface),
    "enum_declaration" => Some(TypeKind::Enum),
    "record_declaration" => Some(TypeKind::Record),
    "object_declaration" => Some(TypeKind::Object),
    "type_alias" => Some(TypeKind::TypeAlias),
    _ => None,
  };

  if let Some(type_kind) = type_kind_opt {
    let declared_name = extract_jvm_type(node, source, ext, type_kind, enclosing_type, parsed);
    let next_enclosing = declared_name.as_deref().or(enclosing_type);
    let mut cursor = node.walk();
    for child in node.children(&mut cursor) {
      traverse_jvm_node(child, source, ext, next_enclosing, parsed);
    }
    return;
  }

  if (ext == "java" && kind == "method_declaration")
    || (ext == "kt" && kind == "function_declaration")
  {
    extract_jvm_function(node, source, ext, enclosing_type, parsed);
  }

  let mut cursor = node.walk();
  for child in node.children(&mut cursor) {
    traverse_jvm_node(child, source, ext, enclosing_type, parsed);
  }
}

fn detect_kotlin_or_java_class_kind(node: Node<'_>, source: &str, ext: &str) -> TypeKind {
  if ext == "kt" {
    let mut cursor = node.walk();
    for child in node.children(&mut cursor) {
      if child.kind() == "interface" {
        return TypeKind::Interface;
      }
      if child.kind() == "enum"
        || (child.kind() == "modifiers" && node_text(child, source).contains("enum"))
      {
        return TypeKind::Enum;
      }
    }
  }
  TypeKind::Class
}

fn extract_jvm_import(node: Node<'_>, source: &str, parsed: &mut ParsedFile) {
  let mut import_path = String::new();
  let mut is_wildcard = node_text(node, source).trim_end_matches(';').trim().ends_with(".*");
  let mut cursor = node.walk();
  for child in node.children(&mut cursor) {
    match child.kind() {
      "scoped_identifier" | "qualified_identifier" | "identifier" | "simple_identifier" => {
        import_path = node_text(child, source).to_string();
      }
      "*" | "asterisk" | "wildcard" | "wildcard_import" => is_wildcard = true,
      _ => {}
    }
  }
  if let Some(stripped) = import_path.strip_suffix(".*") {
    import_path = stripped.to_string();
    is_wildcard = true;
  }
  if !import_path.is_empty() {
    parsed.raw_imports.push(RawImport {
      specifier: import_path,
      is_type_only: false,
      is_wildcard,
    });
  }
}

fn parse_jvm_modifiers(
  modifiers_node: Node<'_>,
  source: &str,
  default_visibility: Visibility,
) -> (Visibility, std::collections::BTreeSet<Modifier>, Vec<String>) {
  let mut visibility = default_visibility;
  let mut modifiers = std::collections::BTreeSet::new();
  let mut annotations = Vec::new();

  let mut cursor = modifiers_node.walk();
  for child in modifiers_node.children(&mut cursor) {
    let kind = child.kind();
    let text = node_text(child, source).trim();
    match kind {
      "marker_annotation" | "annotation" => {
        annotations.push(text.to_string());
      }
      "abstract" => {
        modifiers.insert(Modifier::Abstract);
      }
      "final" => {
        modifiers.insert(Modifier::Final);
      }
      "static" => {
        modifiers.insert(Modifier::Static);
      }
      "public" => visibility = Visibility::Public,
      "protected" => visibility = Visibility::Protected,
      "internal" => visibility = Visibility::Internal,
      "private" => visibility = Visibility::Private,
      _ => {
        // Kotlin wraps modifiers in `visibility_modifier`, `inheritance_modifier`, `function_modifier`, etc.
        match text {
          "public" => visibility = Visibility::Public,
          "protected" => visibility = Visibility::Protected,
          "internal" => visibility = Visibility::Internal,
          "private" => visibility = Visibility::Private,
          "abstract" => {
            modifiers.insert(Modifier::Abstract);
          }
          "final" => {
            modifiers.insert(Modifier::Final);
          }
          "suspend" => {
            modifiers.insert(Modifier::Async);
          }
          _ => {
            if text.starts_with('@') {
              annotations.push(text.to_string());
            }
          }
        }
      }
    }
  }

  if visibility == Visibility::Public {
    modifiers.insert(Modifier::Exported);
  }

  (visibility, modifiers, annotations)
}

fn extract_jvm_type(
  node: Node<'_>,
  source: &str,
  ext: &str,
  kind: TypeKind,
  enclosing_type: Option<&str>,
  parsed: &mut ParsedFile,
) -> Option<String> {
  // Kotlin default visibility is Public; Java default is Internal (package-private),
  // though historically Archest treated top-level JVM types as exported unless private.
  let default_vis = if ext == "kt" {
    Visibility::Public
  } else {
    Visibility::Internal
  };

  let (visibility, mut modifiers, annotations) =
    if let Some(mod_node) = find_child_by_field_or_kind(node, "modifiers", &["modifiers"]) {
      parse_jvm_modifiers(mod_node, source, default_vis)
    } else {
      (default_vis, std::collections::BTreeSet::new(), Vec::new())
    };

  if visibility != Visibility::Private {
    modifiers.insert(Modifier::Exported);
  }
  if kind == TypeKind::Interface {
    modifiers.insert(Modifier::Abstract);
  }

  let name = find_child_by_field_or_kind(node, "name", &["type_identifier", "simple_identifier", "identifier"])
    .map(|n| node_text(n, source).to_string());

  let mut decl = TypeDecl {
    name: name.clone(),
    kind,
    is_class_like: kind != TypeKind::TypeAlias,
    is_top_level: enclosing_type.is_none(),
    visibility,
    modifiers,
    annotations,
    metrics: compute_metrics(node, source, &JVM_METRIC_RULES),
    span: node_span(node),
    ..Default::default()
  };

  if ext == "java" {
    extract_java_heritage(node, source, &mut decl);
  } else if ext == "kt" {
    extract_kotlin_heritage(node, source, &mut decl);
  }

  if let Some(body) = find_child_by_field_or_kind(
    node,
    "body",
    &["class_body", "interface_body", "enum_body", "enum_class_body"],
  ) {
    extract_jvm_fields(body, source, ext, name.as_deref(), parsed);
  }

  parsed.node.types.push(decl);
  name
}

fn extract_java_heritage(node: Node<'_>, source: &str, decl: &mut TypeDecl) {
  if let Some(superclass) = node.child_by_field_name("superclass") {
    let mut cursor = superclass.walk();
    for child in superclass.children(&mut cursor) {
      if matches!(child.kind(), "type_identifier" | "scoped_type_identifier") {
        decl.extends.push(node_text(child, source).to_string());
      } else if child.kind() == "generic_type" {
        if let Some(first) = child.child(0) {
          decl.extends.push(node_text(first, source).to_string());
        }
      }
    }
  }
  if let Some(interfaces) = find_child_by_field_or_kind(
    node,
    "interfaces",
    &["super_interfaces", "extends_interfaces"],
  ) {
    let mut cursor = interfaces.walk();
    for child in interfaces.children(&mut cursor) {
      if child.kind() == "type_list" {
        let mut list_cursor = child.walk();
        for item in child.children(&mut list_cursor) {
          if matches!(item.kind(), "type_identifier" | "scoped_type_identifier") {
            let target = if decl.kind == TypeKind::Interface {
              &mut decl.extends
            } else {
              &mut decl.implements
            };
            target.push(node_text(item, source).to_string());
          } else if item.kind() == "generic_type" {
            if let Some(first) = item.child(0) {
              let target = if decl.kind == TypeKind::Interface {
                &mut decl.extends
              } else {
                &mut decl.implements
              };
              target.push(node_text(first, source).to_string());
            }
          }
        }
      }
    }
  }
}

fn extract_kotlin_heritage(node: Node<'_>, source: &str, decl: &mut TypeDecl) {
  let mut cursor = node.walk();
  for child in node.children(&mut cursor) {
    if child.kind() == "delegation_specifier" {
      parse_single_kotlin_delegation_specifier(child, source, decl);
    } else if child.kind() == "delegation_specifiers" {
      let mut inner_cursor = child.walk();
      for spec in child.children(&mut inner_cursor) {
        parse_single_kotlin_delegation_specifier(spec, source, decl);
      }
    }
  }
}

fn parse_single_kotlin_delegation_specifier(spec: Node<'_>, source: &str, decl: &mut TypeDecl) {
  let target_node = if spec.kind() == "delegation_specifier" {
    spec.named_child(0).unwrap_or(spec)
  } else {
    spec
  };
  match target_node.kind() {
    "user_type" | "type" => {
      let type_name = extract_kotlin_user_type_name(target_node, source);
      if !type_name.is_empty() {
        decl.implements.push(type_name);
      }
    }
    "constructor_invocation" => {
      let mut invoke_cursor = target_node.walk();
      for inner in target_node.children(&mut invoke_cursor) {
        if matches!(inner.kind(), "user_type" | "type") {
          let type_name = extract_kotlin_user_type_name(inner, source);
          if !type_name.is_empty() {
            decl.extends.push(type_name);
          }
        }
      }
    }
    _ => {}
  }
}

fn extract_kotlin_user_type_name(user_type_node: Node<'_>, source: &str) -> String {
  let mut cursor = user_type_node.walk();
  for child in user_type_node.children(&mut cursor) {
    if matches!(
      child.kind(),
      "type_identifier" | "simple_identifier" | "identifier"
    ) {
      return node_text(child, source).to_string();
    }
    if child.kind() == "user_type" {
      return extract_kotlin_user_type_name(child, source);
    }
  }
  let raw = node_text(user_type_node, source);
  raw.split('<').next().unwrap_or(raw).trim().to_string()
}

fn extract_jvm_fields(
  body: Node<'_>,
  source: &str,
  ext: &str,
  parent_type: Option<&str>,
  parsed: &mut ParsedFile,
) {
  let mut body_cursor = body.walk();
  for raw_member in body.children(&mut body_cursor) {
    let member = if raw_member.kind() == "class_member_declaration" {
      raw_member.named_child(0).unwrap_or(raw_member)
    } else {
      raw_member
    };
    let member_kind = member.kind();

    if ext == "java" && member_kind == "field_declaration" {
      let (visibility, mut modifiers, annotations) =
        if let Some(mod_node) = find_child_by_field_or_kind(member, "modifiers", &["modifiers"]) {
          parse_jvm_modifiers(mod_node, source, Visibility::Internal)
        } else {
          (
            Visibility::Internal,
            std::collections::BTreeSet::new(),
            Vec::new(),
          )
        };
      let is_readonly = modifiers.contains(&Modifier::Final);
      if is_readonly {
        modifiers.insert(Modifier::Readonly);
      }

      if let Some(declarator) =
        find_child_by_field_or_kind(member, "declarator", &["variable_declarator"])
      {
        if let Some(name_node) =
          find_child_by_field_or_kind(declarator, "name", &["identifier"])
        {
          parsed.node.fields.push(FieldDecl {
            name: node_text(name_node, source).to_string(),
            parent_type: parent_type.map(str::to_string),
            is_readonly,
            visibility,
            modifiers,
            annotations,
            span: node_span(member),
          });
        }
      }
    } else if ext == "kt" && member_kind == "property_declaration" {
      let (visibility, mut modifiers, annotations) =
        if let Some(mod_node) = find_child_by_field_or_kind(member, "modifiers", &["modifiers"]) {
          parse_jvm_modifiers(mod_node, source, Visibility::Public)
        } else {
          (
            Visibility::Public,
            std::collections::BTreeSet::new(),
            Vec::new(),
          )
        };

      let mut prop_cursor = member.walk();
      let mut is_var = false;
      for child in member.children(&mut prop_cursor) {
        if child.kind() == "var"
          || (child.kind() == "binding_pattern_kind" && node_text(child, source).trim() == "var")
        {
          is_var = true;
        }
      }
      let is_readonly = !is_var;
      if is_readonly {
        modifiers.insert(Modifier::Readonly);
      }

      if let Some(variable) = find_child_by_field_or_kind(
        member,
        "variable_declaration",
        &["variable_declaration"],
      ) {
        if let Some(name_node) = find_child_by_field_or_kind(
          variable,
          "simple_identifier",
          &["simple_identifier", "identifier"],
        ) {
          parsed.node.fields.push(FieldDecl {
            name: node_text(name_node, source).to_string(),
            parent_type: parent_type.map(str::to_string),
            is_readonly,
            visibility,
            modifiers,
            annotations,
            span: node_span(member),
          });
        }
      }
    }
  }
}

fn extract_jvm_function(
  node: Node<'_>,
  source: &str,
  ext: &str,
  enclosing_type: Option<&str>,
  parsed: &mut ParsedFile,
) {
  let default_vis = if ext == "kt" {
    Visibility::Public
  } else {
    Visibility::Internal
  };

  let (visibility, mut modifiers, annotations) =
    if let Some(mod_node) = find_child_by_field_or_kind(node, "modifiers", &["modifiers"]) {
      parse_jvm_modifiers(mod_node, source, default_vis)
    } else {
      (default_vis, std::collections::BTreeSet::new(), Vec::new())
    };

  if visibility != Visibility::Private {
    modifiers.insert(Modifier::Exported);
  }

  let is_top_level = ext == "kt"
    && enclosing_type.is_none()
    && node
      .parent()
      .is_some_and(|parent| parent.kind() == "source_file" || parent.kind() == "kotlin_file");

  let has_explicit_return_type = if ext == "java" {
    true
  } else {
    let mut cursor = node.walk();
    let mut seen_params = false;
    let mut has_return_type = false;
    for child in node.children(&mut cursor) {
      if child.kind() == "function_value_parameters" {
        seen_params = true;
      } else if seen_params
        && matches!(
          child.kind(),
          "type" | "user_type" | "nullable_type" | "function_type" | "type_Reference"
        )
      {
        has_return_type = true;
        break;
      } else if matches!(child.kind(), "function_body" | "block") {
        break;
      }
    }
    has_return_type || node.child_by_field_name("type").is_some()
  };

  let name = find_child_by_field_or_kind(node, "name", &["simple_identifier", "identifier"])
    .map(|n| node_text(n, source).to_string());

  let kind = if enclosing_type.is_some() {
    CallableKind::Method
  } else {
    CallableKind::Function
  };

  parsed.node.callables.push(CallableDecl {
    name,
    kind,
    parent_type: enclosing_type.map(str::to_string),
    is_top_level,
    visibility,
    modifiers,
    annotations,
    has_explicit_return_type,
    metrics: compute_metrics(node, source, &JVM_METRIC_RULES),
    span: node_span(node),
  });
}

#[cfg(test)]
mod tests {
  use super::*;

  #[test]
  fn parses_kotlin_classes_interfaces_objects_and_functions_with_real_names() {
    let fe = JvmFrontend;
    let kt_code = r#"
      package com.example.orders

      interface OrderPort

      abstract class BaseService

      @Service
      class OrderService : BaseService(), OrderPort {
        val id: String = "123"
        var mutableCount: Int = 0

        suspend fun processOrder(orderId: String): Boolean {
          return orderId.isNotEmpty()
        }
      }

      object OrderSingleton

      fun topLevelHelper(): String = "ok"
    "#;

    let parsed = fe.parse_source(Path::new("src/main/kotlin/com/example/orders/OrderService.kt"), kt_code);
    assert_eq!(parsed.node.namespace.as_deref(), Some("com.example.orders"));

    let type_names: Vec<(Option<&str>, TypeKind)> = parsed
      .node
      .types
      .iter()
      .map(|t| (t.name.as_deref(), t.kind))
      .collect();
    assert_eq!(
      type_names,
      vec![
        (Some("OrderPort"), TypeKind::Interface),
        (Some("BaseService"), TypeKind::Class),
        (Some("OrderService"), TypeKind::Class),
        (Some("OrderSingleton"), TypeKind::Object),
      ]
    );

    let order_service = &parsed.node.types[2];
    assert_eq!(order_service.extends, vec!["BaseService"]);
    assert_eq!(order_service.implements, vec!["OrderPort"]);
    assert!(order_service.has_annotation("Service"));

    assert_eq!(parsed.node.fields.len(), 2);
    assert_eq!(parsed.node.fields[0].name, "id");
    assert!(parsed.node.fields[0].is_readonly);
    assert_eq!(parsed.node.fields[1].name, "mutableCount");
    assert!(!parsed.node.fields[1].is_readonly);

    assert_eq!(parsed.node.callables.len(), 2);
    assert_eq!(parsed.node.callables[0].name.as_deref(), Some("processOrder"));
    assert!(parsed.node.callables[0].modifiers.contains(&Modifier::Async));
    assert!(parsed.node.callables[0].has_explicit_return_type);
    assert!(!parsed.node.callables[0].is_top_level);

    assert_eq!(parsed.node.callables[1].name.as_deref(), Some("topLevelHelper"));
    assert!(parsed.node.callables[1].is_top_level);
    assert!(parsed.node.callables[1].has_explicit_return_type);
  }
}
