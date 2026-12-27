//! Language-independent intermediate representation (IR) and DTOs for Archest.

use std::collections::BTreeSet;

use serde::{Deserialize, Serialize};

/// Source code location span (1-based line and column indices).
#[derive(Serialize, Deserialize, Debug, Default, Clone, Copy, PartialEq, Eq)]
pub struct SourceSpan {
  pub start_line: u32,
  pub start_col: u32,
  pub end_line: u32,
  pub end_col: u32,
}

/// Complexity and maintainability metrics for a code unit.
#[derive(Serialize, Deserialize, Debug, Clone, Copy, PartialEq, Eq)]
pub struct CodeMetrics {
  pub cyclomatic_complexity: u32,
  pub maintainability_index: u32,
}

impl Default for CodeMetrics {
  fn default() -> Self {
    Self {
      cyclomatic_complexity: 1,
      maintainability_index: 100,
    }
  }
}

/// Source language identifier for a parsed file.
#[derive(Serialize, Deserialize, Debug, Default, Clone, PartialEq, Eq)]
#[serde(rename_all = "lowercase")]
pub enum LanguageId {
  #[default]
  Unknown,
  TypeScript,
  JavaScript,
  Vue,
  Svelte,
  Java,
  Kotlin,
  Other(String),
}

/// Language-neutral kind of type declaration.
#[derive(Serialize, Deserialize, Debug, Default, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
#[serde(rename_all = "camelCase")]
pub enum TypeKind {
  #[default]
  Class,
  Interface,
  Trait,
  Struct,
  Enum,
  Record,
  Object,
  TypeAlias,
}

impl TypeKind {
  pub fn as_str(&self) -> &'static str {
    match self {
      Self::Class => "class",
      Self::Interface => "interface",
      Self::Trait => "trait",
      Self::Struct => "struct",
      Self::Enum => "enum",
      Self::Record => "record",
      Self::Object => "object",
      Self::TypeAlias => "typeAlias",
    }
  }

  pub fn parse(raw: &str) -> Option<Self> {
    match raw.trim().to_ascii_lowercase().as_str() {
      "class" => Some(Self::Class),
      "interface" => Some(Self::Interface),
      "trait" => Some(Self::Trait),
      "struct" => Some(Self::Struct),
      "enum" => Some(Self::Enum),
      "record" => Some(Self::Record),
      "object" => Some(Self::Object),
      "typealias" | "type_alias" | "type" => Some(Self::TypeAlias),
      _ => None,
    }
  }
}

/// Access/export visibility normalized across languages.
#[derive(Serialize, Deserialize, Debug, Default, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
#[serde(rename_all = "lowercase")]
pub enum Visibility {
  Public,
  Protected,
  Internal,
  #[default]
  Private,
}

/// Declaration modifiers normalized across languages.
#[derive(Serialize, Deserialize, Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
#[serde(rename_all = "lowercase")]
pub enum Modifier {
  Exported,
  Default,
  Abstract,
  Final,
  Static,
  Async,
  Readonly,
  Const,
}

/// Language-independent representation of a declared type (class, interface, struct, trait, enum, record, etc.).
#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct TypeDecl {
  pub name: Option<String>,
  pub kind: TypeKind,
  /// True when this declaration participates in traditional `getClasses()` queries for its ecosystem.
  pub is_class_like: bool,
  pub is_top_level: bool,
  pub visibility: Visibility,
  pub modifiers: BTreeSet<Modifier>,
  pub extends: Vec<String>,
  pub implements: Vec<String>,
  pub annotations: Vec<String>,
  pub metrics: CodeMetrics,
  pub span: SourceSpan,
}

impl Default for TypeDecl {
  fn default() -> Self {
    Self {
      name: None,
      kind: TypeKind::Class,
      is_class_like: true,
      is_top_level: true,
      visibility: Visibility::Private,
      modifiers: BTreeSet::new(),
      extends: Vec::new(),
      implements: Vec::new(),
      annotations: Vec::new(),
      metrics: CodeMetrics::default(),
      span: SourceSpan::default(),
    }
  }
}

impl TypeDecl {
  pub fn has_modifier_name(&self, modifier_str: &str) -> Result<bool, String> {
    match modifier_str {
      "export" => Ok(self.modifiers.contains(&Modifier::Exported)),
      "default" => Ok(self.modifiers.contains(&Modifier::Default)),
      "abstract" => Ok(self.modifiers.contains(&Modifier::Abstract)),
      "final" => Ok(self.modifiers.contains(&Modifier::Final)),
      "static" => Ok(self.modifiers.contains(&Modifier::Static)),
      "readonly" => Ok(self.modifiers.contains(&Modifier::Readonly)),
      "public" => Ok(self.visibility == Visibility::Public),
      "protected" => Ok(self.visibility == Visibility::Protected),
      "internal" => Ok(self.visibility == Visibility::Internal),
      "private" => Ok(self.visibility == Visibility::Private),
      other => Err(format!("Modifier {other} is not fully supported.")),
    }
  }

  pub fn has_annotation(&self, target: &str) -> bool {
    let normalized_target = normalize_annotation_name(target);
    self
      .annotations
      .iter()
      .any(|ann| ann == target || normalize_annotation_name(ann) == normalized_target)
  }
}

pub fn normalize_annotation_name(raw: &str) -> &str {
  let trimmed = raw.trim().trim_start_matches('@');
  match trimmed.find('(') {
    Some(idx) => trimmed[..idx].trim(),
    None => trimmed,
  }
}

#[derive(Serialize, Deserialize, Debug, Default, Clone, Copy, PartialEq, Eq)]
#[serde(rename_all = "lowercase")]
pub enum CallableKind {
  #[default]
  Function,
  Method,
  Constructor,
}

/// Language-independent representation of a function, method, or constructor.
#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct CallableDecl {
  pub name: Option<String>,
  pub kind: CallableKind,
  pub parent_type: Option<String>,
  pub is_top_level: bool,
  pub visibility: Visibility,
  pub modifiers: BTreeSet<Modifier>,
  pub annotations: Vec<String>,
  pub has_explicit_return_type: bool,
  pub metrics: CodeMetrics,
  pub span: SourceSpan,
}

impl Default for CallableDecl {
  fn default() -> Self {
    Self {
      name: None,
      kind: CallableKind::Function,
      parent_type: None,
      is_top_level: false,
      visibility: Visibility::Private,
      modifiers: BTreeSet::new(),
      annotations: Vec::new(),
      has_explicit_return_type: false,
      metrics: CodeMetrics::default(),
      span: SourceSpan::default(),
    }
  }
}

impl CallableDecl {
  pub fn has_modifier_name(&self, modifier_str: &str) -> Result<bool, String> {
    match modifier_str {
      "export" => Ok(self.modifiers.contains(&Modifier::Exported)),
      "default" => Ok(self.modifiers.contains(&Modifier::Default)),
      "abstract" => Ok(self.modifiers.contains(&Modifier::Abstract)),
      "async" => Ok(self.modifiers.contains(&Modifier::Async)),
      "static" => Ok(self.modifiers.contains(&Modifier::Static)),
      "final" => Ok(self.modifiers.contains(&Modifier::Final)),
      "public" => Ok(self.visibility == Visibility::Public),
      "protected" => Ok(self.visibility == Visibility::Protected),
      "internal" => Ok(self.visibility == Visibility::Internal),
      "private" => Ok(self.visibility == Visibility::Private),
      other => Err(format!("Modifier {other} is not fully supported.")),
    }
  }
}

/// Language-independent representation of a property or struct/class field.
#[derive(Serialize, Deserialize, Debug, Default, Clone)]
pub struct FieldDecl {
  pub name: String,
  pub parent_type: Option<String>,
  pub is_readonly: bool,
  pub visibility: Visibility,
  pub modifiers: BTreeSet<Modifier>,
  pub annotations: Vec<String>,
  pub span: SourceSpan,
}

/// Language-independent representation of a parsed file in a workspace.
#[derive(Serialize, Deserialize, Debug, Default, Clone)]
pub struct FileNode {
  pub path: String,
  pub language: LanguageId,
  pub namespace: Option<String>,
  pub types: Vec<TypeDecl>,
  pub callables: Vec<CallableDecl>,
  pub fields: Vec<FieldDecl>,
  pub dependencies: Vec<String>,
  pub external_dependencies: Vec<String>,
  pub type_dependencies: Vec<String>,
  pub external_type_dependencies: Vec<String>,
}

/// Root intermediate representation of an analyzed workspace.
#[derive(Serialize, Deserialize, Debug, Default, Clone)]
pub struct ProjectIr {
  pub project_root: Option<String>,
  pub files: Vec<FileNode>,
}

/// In-memory virtual file input used for fast testing and programmatic parsing.
#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct VirtualFile {
  pub path: String,
  pub content: String,
}

// ---------------------------------------------------------------------------
// Backward-compatible DTO projection (`ProjectData`, `FileData`, `TypeData`, etc.)
// ---------------------------------------------------------------------------

#[derive(Serialize, Deserialize, Debug, Default, Clone)]
pub struct ProjectData {
  pub files: Vec<FileData>,
  #[serde(rename = "projectRoot", skip_serializing_if = "Option::is_none")]
  pub project_root: Option<String>,
}

#[derive(Serialize, Deserialize, Debug, Default, Clone)]
pub struct FileData {
  pub path: String,
  #[serde(default)]
  pub classes: Vec<ClassData>,
  #[serde(default)]
  pub types: Vec<TypeData>,
  #[serde(default)]
  pub functions: Vec<FunctionData>,
  #[serde(default)]
  pub properties: Vec<PropertyData>,
  #[serde(default)]
  pub dependencies: Vec<String>,
  #[serde(default)]
  pub external_dependencies: Vec<String>,
  #[serde(default)]
  pub type_dependencies: Vec<String>,
  #[serde(default)]
  pub external_type_dependencies: Vec<String>,
  #[serde(default)]
  pub package_name: Option<String>,
}

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct TypeData {
  pub name: Option<String>,
  pub kind: String,
  #[serde(default)]
  pub is_exported: bool,
  #[serde(default)]
  pub is_default: bool,
  #[serde(default)]
  pub is_abstract: bool,
  #[serde(default = "default_true")]
  pub is_top_level: bool,
  #[serde(default)]
  pub extends: Option<String>,
  #[serde(default)]
  pub supertypes: Vec<String>,
  #[serde(default)]
  pub implements: Vec<String>,
  #[serde(default)]
  pub decorators: Vec<String>,
  #[serde(default = "default_complexity")]
  pub cyclomatic_complexity: u32,
  #[serde(default = "default_mi")]
  pub maintainability_index: u32,
}

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct ClassData {
  pub name: Option<String>,
  #[serde(default)]
  pub is_exported: bool,
  #[serde(default)]
  pub is_default: bool,
  #[serde(default)]
  pub is_abstract: bool,
  #[serde(default)]
  pub extends: Option<String>,
  #[serde(default)]
  pub implements: Vec<String>,
  #[serde(default)]
  pub decorators: Vec<String>,
  #[serde(default = "default_complexity")]
  pub cyclomatic_complexity: u32,
  #[serde(default = "default_mi")]
  pub maintainability_index: u32,
}

impl Default for ClassData {
  fn default() -> Self {
    Self {
      name: None,
      is_exported: false,
      is_default: false,
      is_abstract: false,
      extends: None,
      implements: Vec::new(),
      decorators: Vec::new(),
      cyclomatic_complexity: 1,
      maintainability_index: 100,
    }
  }
}

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct FunctionData {
  pub name: Option<String>,
  #[serde(default)]
  pub is_exported: bool,
  #[serde(default)]
  pub is_async: bool,
  #[serde(default)]
  pub is_top_level: bool,
  #[serde(default)]
  pub has_explicit_return_type: bool,
  #[serde(default = "default_complexity")]
  pub cyclomatic_complexity: u32,
  #[serde(default = "default_mi")]
  pub maintainability_index: u32,
}

impl Default for FunctionData {
  fn default() -> Self {
    Self {
      name: None,
      is_exported: false,
      is_async: false,
      is_top_level: false,
      has_explicit_return_type: false,
      cyclomatic_complexity: 1,
      maintainability_index: 100,
    }
  }
}

#[derive(Serialize, Deserialize, Debug, Default, Clone)]
pub struct PropertyData {
  pub name: String,
  #[serde(default)]
  pub is_readonly: bool,
}

fn default_true() -> bool {
  true
}

fn default_complexity() -> u32 {
  1
}

fn default_mi() -> u32 {
  100
}

impl From<&TypeDecl> for TypeData {
  fn from(decl: &TypeDecl) -> Self {
    Self {
      name: decl.name.clone(),
      kind: decl.kind.as_str().to_string(),
      is_exported: decl.modifiers.contains(&Modifier::Exported),
      is_default: decl.modifiers.contains(&Modifier::Default),
      is_abstract: decl.modifiers.contains(&Modifier::Abstract),
      is_top_level: decl.is_top_level,
      extends: decl.extends.first().cloned(),
      supertypes: decl.extends.clone(),
      implements: decl.implements.clone(),
      decorators: decl.annotations.clone(),
      cyclomatic_complexity: decl.metrics.cyclomatic_complexity,
      maintainability_index: decl.metrics.maintainability_index,
    }
  }
}

impl From<&TypeDecl> for ClassData {
  fn from(decl: &TypeDecl) -> Self {
    Self {
      name: decl.name.clone(),
      is_exported: decl.modifiers.contains(&Modifier::Exported),
      is_default: decl.modifiers.contains(&Modifier::Default),
      is_abstract: decl.modifiers.contains(&Modifier::Abstract),
      extends: decl.extends.first().cloned(),
      implements: decl.implements.clone(),
      decorators: decl.annotations.clone(),
      cyclomatic_complexity: decl.metrics.cyclomatic_complexity,
      maintainability_index: decl.metrics.maintainability_index,
    }
  }
}

impl From<&CallableDecl> for FunctionData {
  fn from(decl: &CallableDecl) -> Self {
    Self {
      name: decl.name.clone(),
      is_exported: decl.modifiers.contains(&Modifier::Exported),
      is_async: decl.modifiers.contains(&Modifier::Async),
      is_top_level: decl.is_top_level,
      has_explicit_return_type: decl.has_explicit_return_type,
      cyclomatic_complexity: decl.metrics.cyclomatic_complexity,
      maintainability_index: decl.metrics.maintainability_index,
    }
  }
}

impl From<&FieldDecl> for PropertyData {
  fn from(decl: &FieldDecl) -> Self {
    Self {
      name: decl.name.clone(),
      is_readonly: decl.is_readonly,
    }
  }
}

impl From<&FileNode> for FileData {
  fn from(node: &FileNode) -> Self {
    Self {
      path: node.path.clone(),
      classes: node
        .types
        .iter()
        .filter(|t| t.is_class_like)
        .map(ClassData::from)
        .collect(),
      types: node.types.iter().map(TypeData::from).collect(),
      functions: node.callables.iter().map(FunctionData::from).collect(),
      properties: node.fields.iter().map(PropertyData::from).collect(),
      dependencies: node.dependencies.clone(),
      external_dependencies: node.external_dependencies.clone(),
      type_dependencies: node.type_dependencies.clone(),
      external_type_dependencies: node.external_type_dependencies.clone(),
      package_name: node.namespace.clone(),
    }
  }
}

impl From<&ProjectIr> for ProjectData {
  fn from(ir: &ProjectIr) -> Self {
    Self {
      files: ir.files.iter().map(FileData::from).collect(),
      project_root: ir.project_root.clone(),
    }
  }
}

impl From<ProjectData> for ProjectIr {
  fn from(data: ProjectData) -> Self {
    let files = data
      .files
      .into_iter()
      .map(|f| {
        let types: Vec<TypeDecl> = if !f.types.is_empty() {
          f.types
            .into_iter()
            .map(|t| {
              let mut modifiers = BTreeSet::new();
              if t.is_exported {
                modifiers.insert(Modifier::Exported);
              }
              if t.is_default {
                modifiers.insert(Modifier::Default);
              }
              if t.is_abstract {
                modifiers.insert(Modifier::Abstract);
              }
              let kind = TypeKind::parse(&t.kind).unwrap_or(TypeKind::Class);
              let supertypes = if !t.supertypes.is_empty() {
                t.supertypes
              } else {
                t.extends.into_iter().collect()
              };
              TypeDecl {
                name: t.name,
                kind,
                is_class_like: kind == TypeKind::Class,
                is_top_level: t.is_top_level,
                visibility: if t.is_exported {
                  Visibility::Public
                } else {
                  Visibility::Private
                },
                modifiers,
                extends: supertypes,
                implements: t.implements,
                annotations: t.decorators,
                metrics: CodeMetrics {
                  cyclomatic_complexity: t.cyclomatic_complexity,
                  maintainability_index: t.maintainability_index,
                },
                span: SourceSpan::default(),
              }
            })
            .collect()
        } else {
          f.classes
            .into_iter()
            .map(|c| {
              let mut modifiers = BTreeSet::new();
              if c.is_exported {
                modifiers.insert(Modifier::Exported);
              }
              if c.is_default {
                modifiers.insert(Modifier::Default);
              }
              if c.is_abstract {
                modifiers.insert(Modifier::Abstract);
              }
              TypeDecl {
                name: c.name,
                kind: TypeKind::Class,
                is_class_like: true,
                is_top_level: true,
                visibility: if c.is_exported {
                  Visibility::Public
                } else {
                  Visibility::Private
                },
                modifiers,
                extends: c.extends.into_iter().collect(),
                implements: c.implements,
                annotations: c.decorators,
                metrics: CodeMetrics {
                  cyclomatic_complexity: c.cyclomatic_complexity,
                  maintainability_index: c.maintainability_index,
                },
                span: SourceSpan::default(),
              }
            })
            .collect()
        };

        let callables = f
          .functions
          .into_iter()
          .map(|fn_data| {
            let mut modifiers = BTreeSet::new();
            if fn_data.is_exported {
              modifiers.insert(Modifier::Exported);
            }
            if fn_data.is_async {
              modifiers.insert(Modifier::Async);
            }
            CallableDecl {
              name: fn_data.name,
              kind: CallableKind::Function,
              parent_type: None,
              is_top_level: fn_data.is_top_level,
              visibility: if fn_data.is_exported {
                Visibility::Public
              } else {
                Visibility::Private
              },
              modifiers,
              annotations: Vec::new(),
              has_explicit_return_type: fn_data.has_explicit_return_type,
              metrics: CodeMetrics {
                cyclomatic_complexity: fn_data.cyclomatic_complexity,
                maintainability_index: fn_data.maintainability_index,
              },
              span: SourceSpan::default(),
            }
          })
          .collect();

        let fields = f
          .properties
          .into_iter()
          .map(|p| {
            let mut modifiers = BTreeSet::new();
            if p.is_readonly {
              modifiers.insert(Modifier::Readonly);
            }
            FieldDecl {
              name: p.name,
              parent_type: None,
              is_readonly: p.is_readonly,
              visibility: Visibility::Public,
              modifiers,
              annotations: Vec::new(),
              span: SourceSpan::default(),
            }
          })
          .collect();

        FileNode {
          path: f.path,
          language: LanguageId::Unknown,
          namespace: f.package_name,
          types,
          callables,
          fields,
          dependencies: f.dependencies,
          external_dependencies: f.external_dependencies,
          type_dependencies: f.type_dependencies,
          external_type_dependencies: f.external_type_dependencies,
        }
      })
      .collect();

    ProjectIr {
      project_root: data.project_root,
      files,
    }
  }
}

/// Evaluation outcome of an architectural rule check.
#[derive(Serialize, Deserialize, Debug, Default, Clone, PartialEq, Eq)]
pub struct RuleReport {
  pub pass: bool,
  pub message: String,
}

// ---------------------------------------------------------------------------
// Query Specifications & Layered Architecture Specifications
// ---------------------------------------------------------------------------

#[derive(Serialize, Deserialize, Debug, Default, Clone)]
#[serde(rename_all = "camelCase")]
pub struct TypeQuery {
  pub kind: Option<String>,
  pub in_folder: Option<String>,
  pub match_name_pattern: Option<String>,
  pub with_decorator: Option<String>,
  pub extending: Option<String>,
  pub implementing: Option<String>,
  pub having_modifier: Option<String>,
  #[serde(default)]
  pub classes_only: bool,
}

#[derive(Serialize, Deserialize, Debug, Default, Clone)]
#[serde(rename_all = "camelCase")]
pub struct FunctionQuery {
  pub in_folder: Option<String>,
  pub match_name_pattern: Option<String>,
  pub is_top_level: Option<bool>,
}

#[derive(Serialize, Deserialize, Debug, Default, Clone)]
#[serde(rename_all = "camelCase")]
pub struct PropertyQuery {
  pub in_folder: Option<String>,
  pub match_name_pattern: Option<String>,
}

#[derive(Serialize, Deserialize, Debug, Default, Clone)]
#[serde(rename_all = "camelCase")]
pub struct FileQuery {
  pub in_folder: Option<String>,
  pub match_name_pattern: Option<String>,
  pub with_function: Option<FunctionQuery>,
  pub with_class: Option<TypeQuery>,
  pub with_type: Option<TypeQuery>,
}

#[derive(Serialize, Deserialize, Debug, Clone)]
#[serde(rename_all = "camelCase")]
pub struct LayerDef {
  pub name: String,
  pub folder_pattern: String,
}

#[derive(Serialize, Deserialize, Debug, Clone)]
#[serde(tag = "kind", rename_all = "camelCase")]
pub enum LayerConstraint {
  NotAccessedByAny {
    target_layer: String,
  },
  OnlyAccessedBy {
    target_layer: String,
    allowed_layers: Vec<String>,
  },
}

#[derive(Serialize, Deserialize, Debug, Default, Clone)]
#[serde(rename_all = "camelCase")]
pub struct LayeredArchitectureSpec {
  pub layers: Vec<LayerDef>,
  pub constraints: Vec<LayerConstraint>,
}
