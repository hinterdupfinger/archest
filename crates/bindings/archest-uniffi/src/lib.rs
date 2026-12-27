//! Multi-language UniFFI bindings for Archest (supporting Kotlin/JVM, Python, Swift, Ruby, etc.).

use std::collections::{BTreeMap, BTreeSet};
use std::path::Path;

use archest_engine::locators::{
  self, LocatedCallable, LocatedField, LocatedSlices, LocatedType,
};
use archest_engine::pattern::PatternMatcher;
use archest_engine::rules;
use archest_engine::EngineProject;
use archest_ir::{
  CallableDecl, CodeMetrics, FieldDecl, FileNode, FileQuery, FunctionQuery, LayerConstraint,
  LayerDef, LayeredArchitectureSpec, Modifier, ProjectData, PropertyQuery, RuleReport, SourceSpan,
  TypeDecl, TypeKind, TypeQuery, VirtualFile, Visibility,
};

#[derive(Debug, thiserror::Error, uniffi::Error)]
#[uniffi(flat_error)]
pub enum ArchestFfiError {
  #[error("{reason}")]
  InvalidArgument { reason: String },
}

impl From<String> for ArchestFfiError {
  fn from(reason: String) -> Self {
    Self::InvalidArgument { reason }
  }
}

#[derive(uniffi::Record, Debug, Clone)]
pub struct FfiRuleResult {
  pub pass: bool,
  pub message: String,
}

impl From<RuleReport> for FfiRuleResult {
  fn from(report: RuleReport) -> Self {
    Self {
      pass: report.pass,
      message: report.message,
    }
  }
}

#[derive(uniffi::Record, Debug, Clone)]
pub struct FfiVirtualFile {
  pub path: String,
  pub content: String,
}

// ---------------------------------------------------------------------------
// Typed DTO Records (eliminates need for Jackson / JSON parsing in host SDKs!)
// ---------------------------------------------------------------------------

#[derive(uniffi::Record, Debug, Clone)]
pub struct FfiClassData {
  pub name: Option<String>,
  pub is_exported: bool,
  pub is_default: bool,
  pub is_abstract: bool,
  pub is_top_level: bool,
  pub extends_class: Option<String>,
  pub implements_interfaces: Vec<String>,
  pub decorators: Vec<String>,
  pub cyclomatic_complexity: i64,
  pub maintainability_index: i64,
}

#[derive(uniffi::Record, Debug, Clone)]
pub struct FfiTypeData {
  pub name: Option<String>,
  pub kind: String,
  pub is_exported: bool,
  pub is_default: bool,
  pub is_abstract: bool,
  pub is_top_level: bool,
  pub extends_types: Vec<String>,
  pub implements_interfaces: Vec<String>,
  pub decorators: Vec<String>,
  pub cyclomatic_complexity: i64,
  pub maintainability_index: i64,
}

#[derive(uniffi::Record, Debug, Clone)]
pub struct FfiFunctionData {
  pub name: Option<String>,
  pub is_exported: bool,
  pub is_async: bool,
  pub is_top_level: bool,
  pub has_explicit_return_type: bool,
  pub cyclomatic_complexity: i64,
  pub maintainability_index: i64,
}

#[derive(uniffi::Record, Debug, Clone)]
pub struct FfiPropertyData {
  pub name: String,
  pub is_readonly: bool,
}

#[derive(uniffi::Record, Debug, Clone)]
pub struct FfiFileData {
  pub path: String,
  pub package_name: Option<String>,
  pub classes: Vec<FfiClassData>,
  pub types: Vec<FfiTypeData>,
  pub functions: Vec<FfiFunctionData>,
  pub properties: Vec<FfiPropertyData>,
  pub dependencies: Vec<String>,
  pub external_dependencies: Vec<String>,
}

#[derive(uniffi::Record, Debug, Clone)]
pub struct FfiProjectData {
  pub files: Vec<FfiFileData>,
  pub project_root: Option<String>,
}

#[derive(uniffi::Record, Debug, Clone)]
pub struct FfiLocatedClass {
  pub class_data: FfiClassData,
  pub file_path: String,
}

#[derive(uniffi::Record, Debug, Clone)]
pub struct FfiLocatedType {
  pub type_data: FfiTypeData,
  pub file_path: String,
}

#[derive(uniffi::Record, Debug, Clone)]
pub struct FfiLocatedFunction {
  pub function_data: FfiFunctionData,
  pub file_path: String,
}

#[derive(uniffi::Record, Debug, Clone)]
pub struct FfiLocatedProperty {
  pub property_data: FfiPropertyData,
  pub file_path: String,
}

#[derive(uniffi::Record, Debug, Clone)]
pub struct FfiSliceGroup {
  pub slice_id: String,
  pub files: Vec<FfiFileData>,
}

#[derive(uniffi::Record, Debug, Clone)]
pub struct FfiLocatedSlices {
  pub pattern: String,
  pub slice_ids: Vec<String>,
  pub groups: Vec<FfiSliceGroup>,
}

// ---------------------------------------------------------------------------
// Typed Query & Layer Records
// ---------------------------------------------------------------------------

#[derive(uniffi::Record, Debug, Default, Clone)]
pub struct FfiTypeQuery {
  pub kind: Option<String>,
  pub in_folder: Option<String>,
  pub match_name_pattern: Option<String>,
  pub with_decorator: Option<String>,
  pub extending: Option<String>,
  pub implementing: Option<String>,
  pub having_modifier: Option<String>,
}

impl FfiTypeQuery {
  fn into_ir(self, classes_only: bool) -> TypeQuery {
    TypeQuery {
      kind: self.kind,
      in_folder: self.in_folder,
      match_name_pattern: self.match_name_pattern,
      with_decorator: self.with_decorator,
      extending: self.extending,
      implementing: self.implementing,
      having_modifier: self.having_modifier,
      classes_only,
    }
  }
}

#[derive(uniffi::Record, Debug, Default, Clone)]
pub struct FfiFunctionQuery {
  pub in_folder: Option<String>,
  pub match_name_pattern: Option<String>,
  pub is_top_level: Option<bool>,
}

impl From<FfiFunctionQuery> for FunctionQuery {
  fn from(q: FfiFunctionQuery) -> Self {
    Self {
      in_folder: q.in_folder,
      match_name_pattern: q.match_name_pattern,
      is_top_level: q.is_top_level,
    }
  }
}

#[derive(uniffi::Record, Debug, Default, Clone)]
pub struct FfiPropertyQuery {
  pub in_folder: Option<String>,
  pub match_name_pattern: Option<String>,
}

impl From<FfiPropertyQuery> for PropertyQuery {
  fn from(q: FfiPropertyQuery) -> Self {
    Self {
      in_folder: q.in_folder,
      match_name_pattern: q.match_name_pattern,
    }
  }
}

#[derive(uniffi::Record, Debug, Default, Clone)]
pub struct FfiFileQuery {
  pub in_folder: Option<String>,
  pub match_name_pattern: Option<String>,
  pub with_function: Option<FfiFunctionQuery>,
  pub with_class: Option<FfiTypeQuery>,
  pub with_type: Option<FfiTypeQuery>,
}

impl From<FfiFileQuery> for FileQuery {
  fn from(q: FfiFileQuery) -> Self {
    Self {
      in_folder: q.in_folder,
      match_name_pattern: q.match_name_pattern,
      with_function: q.with_function.map(Into::into),
      with_class: q.with_class.map(|c| c.into_ir(true)),
      with_type: q.with_type.map(|t| t.into_ir(false)),
    }
  }
}

#[derive(uniffi::Record, Debug, Clone)]
pub struct FfiLayerDef {
  pub name: String,
  pub folder_pattern: String,
}

#[derive(uniffi::Record, Debug, Clone)]
pub struct FfiLayerConstraint {
  pub target_layer: String,
  pub not_accessed_by_any: bool,
  pub allowed_layers: Vec<String>,
}

// ---------------------------------------------------------------------------
// Conversion Helpers
// ---------------------------------------------------------------------------

fn decl_to_ffi_class(decl: &TypeDecl) -> FfiClassData {
  FfiClassData {
    name: decl.name.clone(),
    is_exported: decl.modifiers.contains(&Modifier::Exported),
    is_default: decl.modifiers.contains(&Modifier::Default),
    is_abstract: decl.modifiers.contains(&Modifier::Abstract),
    is_top_level: decl.is_top_level,
    extends_class: decl.extends.first().cloned(),
    implements_interfaces: decl.implements.clone(),
    decorators: decl.annotations.clone(),
    cyclomatic_complexity: decl.metrics.cyclomatic_complexity as i64,
    maintainability_index: decl.metrics.maintainability_index as i64,
  }
}

fn decl_to_ffi_type(decl: &TypeDecl) -> FfiTypeData {
  FfiTypeData {
    name: decl.name.clone(),
    kind: decl.kind.as_str().to_string(),
    is_exported: decl.modifiers.contains(&Modifier::Exported),
    is_default: decl.modifiers.contains(&Modifier::Default),
    is_abstract: decl.modifiers.contains(&Modifier::Abstract),
    is_top_level: decl.is_top_level,
    extends_types: decl.extends.clone(),
    implements_interfaces: decl.implements.clone(),
    decorators: decl.annotations.clone(),
    cyclomatic_complexity: decl.metrics.cyclomatic_complexity as i64,
    maintainability_index: decl.metrics.maintainability_index as i64,
  }
}

fn decl_to_ffi_fn(decl: &CallableDecl) -> FfiFunctionData {
  FfiFunctionData {
    name: decl.name.clone(),
    is_exported: decl.modifiers.contains(&Modifier::Exported),
    is_async: decl.modifiers.contains(&Modifier::Async),
    is_top_level: decl.is_top_level,
    has_explicit_return_type: decl.has_explicit_return_type,
    cyclomatic_complexity: decl.metrics.cyclomatic_complexity as i64,
    maintainability_index: decl.metrics.maintainability_index as i64,
  }
}

fn decl_to_ffi_prop(decl: &FieldDecl) -> FfiPropertyData {
  FfiPropertyData {
    name: decl.name.clone(),
    is_readonly: decl.is_readonly,
  }
}

fn node_to_ffi_file(node: &FileNode) -> FfiFileData {
  FfiFileData {
    path: node.path.clone(),
    package_name: node.namespace.clone(),
    classes: node
      .types
      .iter()
      .filter(|t| t.is_class_like)
      .map(decl_to_ffi_class)
      .collect(),
    types: node.types.iter().map(decl_to_ffi_type).collect(),
    functions: node.callables.iter().map(decl_to_ffi_fn).collect(),
    properties: node.fields.iter().map(decl_to_ffi_prop).collect(),
    dependencies: node.dependencies.clone(),
    external_dependencies: node.external_dependencies.clone(),
  }
}

fn ffi_class_to_decl(c: &FfiClassData) -> TypeDecl {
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
    name: c.name.clone(),
    kind: TypeKind::Class,
    is_class_like: true,
    is_top_level: c.is_top_level,
    visibility: if c.is_exported {
      Visibility::Public
    } else {
      Visibility::Private
    },
    modifiers,
    extends: c.extends_class.clone().into_iter().collect(),
    implements: c.implements_interfaces.clone(),
    annotations: c.decorators.clone(),
    metrics: CodeMetrics {
      cyclomatic_complexity: c.cyclomatic_complexity.max(0) as u32,
      maintainability_index: c.maintainability_index.clamp(0, 100) as u32,
    },
    span: SourceSpan::default(),
  }
}

fn ffi_type_to_decl(t: &FfiTypeData) -> TypeDecl {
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
  TypeDecl {
    name: t.name.clone(),
    kind,
    is_class_like: kind != TypeKind::TypeAlias,
    is_top_level: t.is_top_level,
    visibility: if t.is_exported {
      Visibility::Public
    } else {
      Visibility::Private
    },
    modifiers,
    extends: t.extends_types.clone(),
    implements: t.implements_interfaces.clone(),
    annotations: t.decorators.clone(),
    metrics: CodeMetrics {
      cyclomatic_complexity: t.cyclomatic_complexity.max(0) as u32,
      maintainability_index: t.maintainability_index.clamp(0, 100) as u32,
    },
    span: SourceSpan::default(),
  }
}

fn ffi_fn_to_decl(f: &FfiFunctionData) -> CallableDecl {
  let mut modifiers = BTreeSet::new();
  if f.is_exported {
    modifiers.insert(Modifier::Exported);
  }
  if f.is_async {
    modifiers.insert(Modifier::Async);
  }
  CallableDecl {
    name: f.name.clone(),
    kind: archest_ir::CallableKind::Function,
    parent_type: None,
    is_top_level: f.is_top_level,
    visibility: if f.is_exported {
      Visibility::Public
    } else {
      Visibility::Private
    },
    modifiers,
    annotations: Vec::new(),
    has_explicit_return_type: f.has_explicit_return_type,
    metrics: CodeMetrics {
      cyclomatic_complexity: f.cyclomatic_complexity.max(0) as u32,
      maintainability_index: f.maintainability_index.clamp(0, 100) as u32,
    },
    span: SourceSpan::default(),
  }
}

fn ffi_prop_to_decl(p: &FfiPropertyData) -> FieldDecl {
  let mut modifiers = BTreeSet::new();
  if p.is_readonly {
    modifiers.insert(Modifier::Readonly);
  }
  FieldDecl {
    name: p.name.clone(),
    parent_type: None,
    is_readonly: p.is_readonly,
    visibility: Visibility::Public,
    modifiers,
    annotations: Vec::new(),
    span: SourceSpan::default(),
  }
}

fn ffi_file_to_node(f: &FfiFileData) -> FileNode {
  let types: Vec<TypeDecl> = if !f.types.is_empty() {
    f.types.iter().map(ffi_type_to_decl).collect()
  } else {
    f.classes.iter().map(ffi_class_to_decl).collect()
  };
  FileNode {
    path: f.path.clone(),
    namespace: f.package_name.clone(),
    types,
    callables: f.functions.iter().map(ffi_fn_to_decl).collect(),
    fields: f.properties.iter().map(ffi_prop_to_decl).collect(),
    dependencies: f.dependencies.clone(),
    external_dependencies: f.external_dependencies.clone(),
    ..Default::default()
  }
}

// ===========================================================================
// Exported UniFFI Object (`ArchestProject`) & Stateless Rule Functions
// ===========================================================================

#[derive(uniffi::Object)]
pub struct ArchestProject {
  engine: EngineProject,
}

#[uniffi::export]
impl ArchestProject {
  #[uniffi::constructor]
  pub fn parse(files: Vec<String>) -> Self {
    Self {
      engine: EngineProject::parse_files(&files),
    }
  }

  #[uniffi::constructor]
  pub fn from_sources(sources: Vec<FfiVirtualFile>, project_root: Option<String>) -> Self {
    let vfiles: Vec<VirtualFile> = sources
      .into_iter()
      .map(|s| VirtualFile {
        path: s.path,
        content: s.content,
      })
      .collect();
    Self {
      engine: EngineProject::parse_sources(&vfiles, project_root),
    }
  }

  #[uniffi::constructor]
  pub fn scan_directory(dir: String) -> Result<Self, ArchestFfiError> {
    let engine = EngineProject::scan_and_parse(Path::new(&dir), None, None)?;
    Ok(Self { engine })
  }

  #[uniffi::constructor]
  pub fn scan_directory_with_globs(
    dir: String,
    include_globs: Vec<String>,
    exclude_globs: Vec<String>,
  ) -> Result<Self, ArchestFfiError> {
    let inc = if include_globs.is_empty() {
      None
    } else {
      Some(include_globs.as_slice())
    };
    let exc = if exclude_globs.is_empty() {
      None
    } else {
      Some(exclude_globs.as_slice())
    };
    let engine = EngineProject::scan_and_parse(Path::new(&dir), inc, exc)?;
    Ok(Self { engine })
  }

  pub fn project_data(&self) -> FfiProjectData {
    FfiProjectData {
      files: self.engine.ir.files.iter().map(node_to_ffi_file).collect(),
      project_root: self.engine.ir.project_root.clone(),
    }
  }

  pub fn project_data_json(&self) -> String {
    let dto: ProjectData = self.engine.to_project_data();
    serde_json::to_string(&dto).unwrap_or_default()
  }

  // -------------------------------------------------------------------------
  // Native Locators
  // -------------------------------------------------------------------------

  pub fn locate_files(&self, query: FfiFileQuery) -> Result<Vec<FfiFileData>, ArchestFfiError> {
    let ir_q: FileQuery = query.into();
    let matched = locators::locate_files(&self.engine.ir, &ir_q)?;
    Ok(matched.into_iter().map(node_to_ffi_file).collect())
  }

  pub fn locate_classes(
    &self,
    query: FfiTypeQuery,
  ) -> Result<Vec<FfiLocatedClass>, ArchestFfiError> {
    let ir_q = query.into_ir(true);
    let matched = locators::locate_types(&self.engine.ir, &ir_q)?;
    Ok(
      matched
        .into_iter()
        .map(|item| FfiLocatedClass {
          class_data: decl_to_ffi_class(item.decl),
          file_path: item.file_path.to_string(),
        })
        .collect(),
    )
  }

  pub fn locate_types(&self, query: FfiTypeQuery) -> Result<Vec<FfiLocatedType>, ArchestFfiError> {
    let ir_q = query.into_ir(false);
    let matched = locators::locate_types(&self.engine.ir, &ir_q)?;
    Ok(
      matched
        .into_iter()
        .map(|item| FfiLocatedType {
          type_data: decl_to_ffi_type(item.decl),
          file_path: item.file_path.to_string(),
        })
        .collect(),
    )
  }

  pub fn locate_functions(
    &self,
    query: FfiFunctionQuery,
  ) -> Result<Vec<FfiLocatedFunction>, ArchestFfiError> {
    let ir_q: FunctionQuery = query.into();
    let matched = locators::locate_functions(&self.engine.ir, &ir_q)?;
    Ok(
      matched
        .into_iter()
        .map(|item| FfiLocatedFunction {
          function_data: decl_to_ffi_fn(item.decl),
          file_path: item.file_path.to_string(),
        })
        .collect(),
    )
  }

  pub fn locate_properties(
    &self,
    query: FfiPropertyQuery,
  ) -> Result<Vec<FfiLocatedProperty>, ArchestFfiError> {
    let ir_q: PropertyQuery = query.into();
    let matched = locators::locate_properties(&self.engine.ir, &ir_q)?;
    Ok(
      matched
        .into_iter()
        .map(|item| FfiLocatedProperty {
          property_data: decl_to_ffi_prop(item.decl),
          file_path: item.file_path.to_string(),
        })
        .collect(),
    )
  }

  pub fn locate_slices(&self, pattern: String) -> Result<FfiLocatedSlices, ArchestFfiError> {
    let located = locators::locate_slices(&self.engine.ir, &pattern)?;
    let slice_ids: Vec<String> = located.slice_ids.into_iter().collect();
    let groups: Vec<FfiSliceGroup> = located
      .slice_files
      .into_iter()
      .map(|(slice_id, files)| FfiSliceGroup {
        slice_id,
        files: files.into_iter().map(node_to_ffi_file).collect(),
      })
      .collect();
    Ok(FfiLocatedSlices {
      pattern,
      slice_ids,
      groups,
    })
  }

  // -------------------------------------------------------------------------
  // Project-Level Rule Checks
  // -------------------------------------------------------------------------

  pub fn check_file_cycles(&self, locator_files: Vec<String>, is_not: bool) -> FfiRuleResult {
    self
      .engine
      .check_file_cycles_for_paths(&locator_files, is_not)
      .into()
  }

  pub fn check_layered_architecture(
    &self,
    layers: Vec<FfiLayerDef>,
    constraints: Vec<FfiLayerConstraint>,
  ) -> Result<FfiRuleResult, ArchestFfiError> {
    let spec = build_layer_spec(layers, constraints);
    Ok(rules::layers::check_layered_architecture(&self.engine.ir.files, &spec)?.into())
  }
}

fn build_layer_spec(
  layers: Vec<FfiLayerDef>,
  constraints: Vec<FfiLayerConstraint>,
) -> LayeredArchitectureSpec {
  LayeredArchitectureSpec {
    layers: layers
      .into_iter()
      .map(|l| LayerDef {
        name: l.name,
        folder_pattern: l.folder_pattern,
      })
      .collect(),
    constraints: constraints
      .into_iter()
      .map(|c| {
        if c.not_accessed_by_any {
          LayerConstraint::NotAccessedByAny {
            target_layer: c.target_layer,
          }
        } else {
          LayerConstraint::OnlyAccessedBy {
            target_layer: c.target_layer,
            allowed_layers: c.allowed_layers,
          }
        }
      })
      .collect(),
  }
}

// ===========================================================================
// Top-level Stateless UniFFI Rule Evaluators
// ===========================================================================

#[uniffi::export]
pub fn ffi_discover_source_files(dir: String) -> Result<Vec<String>, ArchestFfiError> {
  let registry = archest_engine::FrontendRegistry::default();
  Ok(registry.scan_directory(Path::new(&dir), None, None)?)
}

#[uniffi::export]
pub fn ffi_check_pattern_matches(pattern: String, text: String) -> Result<bool, ArchestFfiError> {
  let matcher = PatternMatcher::new(&pattern)?;
  Ok(matcher.is_match(&text))
}

#[uniffi::export]
pub fn ffi_file_check_depend_on_files_in_folder(
  files: Vec<FfiFileData>,
  folder: String,
  is_not: bool,
) -> FfiRuleResult {
  let nodes: Vec<FileNode> = files.iter().map(ffi_file_to_node).collect();
  let refs: Vec<&FileNode> = nodes.iter().collect();
  rules::files::check_depend_on_files_in_folder(&refs, &folder, is_not).into()
}

#[uniffi::export]
pub fn ffi_file_check_depend_on_external_module(
  files: Vec<FfiFileData>,
  module_pattern: String,
  is_not: bool,
) -> Result<FfiRuleResult, ArchestFfiError> {
  let nodes: Vec<FileNode> = files.iter().map(ffi_file_to_node).collect();
  let refs: Vec<&FileNode> = nodes.iter().collect();
  Ok(
    rules::files::check_depend_on_external_module(&refs, &module_pattern, None, is_not)?.into(),
  )
}

#[uniffi::export]
pub fn ffi_file_check_match_name_pattern(
  files: Vec<FfiFileData>,
  pattern: String,
  is_not: bool,
) -> Result<FfiRuleResult, ArchestFfiError> {
  let nodes: Vec<FileNode> = files.iter().map(ffi_file_to_node).collect();
  let refs: Vec<&FileNode> = nodes.iter().collect();
  Ok(rules::files::check_match_name_pattern(&refs, &pattern, None, is_not)?.into())
}

#[uniffi::export]
pub fn ffi_file_check_have_max_cyclomatic_complexity(
  files: Vec<FfiFileData>,
  max: i64,
  is_not: bool,
) -> FfiRuleResult {
  let nodes: Vec<FileNode> = files.iter().map(ffi_file_to_node).collect();
  let refs: Vec<&FileNode> = nodes.iter().collect();
  rules::files::check_have_max_cyclomatic_complexity(&refs, max.max(0) as u32, is_not).into()
}

#[uniffi::export]
pub fn ffi_file_check_have_min_maintainability_index(
  files: Vec<FfiFileData>,
  min: i64,
  is_not: bool,
) -> FfiRuleResult {
  let nodes: Vec<FileNode> = files.iter().map(ffi_file_to_node).collect();
  let refs: Vec<&FileNode> = nodes.iter().collect();
  rules::files::check_have_min_maintainability_index(&refs, min.max(0) as u32, is_not).into()
}

#[uniffi::export]
pub fn ffi_file_check_have_max_exported_functions(
  files: Vec<FfiFileData>,
  max: i64,
  is_not: bool,
) -> FfiRuleResult {
  let nodes: Vec<FileNode> = files.iter().map(ffi_file_to_node).collect();
  let refs: Vec<&FileNode> = nodes.iter().collect();
  rules::files::check_have_max_exported_functions(&refs, max.max(0) as u32, is_not).into()
}

// Class & Type rule checks
fn eval_ffi_classes<F>(
  items: &[FfiLocatedClass],
  f: F,
) -> Result<FfiRuleResult, ArchestFfiError>
where
  F: FnOnce(&[LocatedType<'_>]) -> Result<RuleReport, String>,
{
  let pairs: Vec<(&str, TypeDecl)> = items
    .iter()
    .map(|i| (i.file_path.as_str(), ffi_class_to_decl(&i.class_data)))
    .collect();
  let located: Vec<LocatedType<'_>> = pairs
    .iter()
    .map(|(file_path, decl)| LocatedType { file_path, decl })
    .collect();
  Ok(f(&located)?.into())
}

fn eval_ffi_types<F>(
  items: &[FfiLocatedType],
  f: F,
) -> Result<FfiRuleResult, ArchestFfiError>
where
  F: FnOnce(&[LocatedType<'_>]) -> Result<RuleReport, String>,
{
  let pairs: Vec<(&str, TypeDecl)> = items
    .iter()
    .map(|i| (i.file_path.as_str(), ffi_type_to_decl(&i.type_data)))
    .collect();
  let located: Vec<LocatedType<'_>> = pairs
    .iter()
    .map(|(file_path, decl)| LocatedType { file_path, decl })
    .collect();
  Ok(f(&located)?.into())
}

#[uniffi::export]
pub fn ffi_class_check_reside_in_folder(
  items: Vec<FfiLocatedClass>,
  folder: String,
  is_not: bool,
) -> Result<FfiRuleResult, ArchestFfiError> {
  eval_ffi_classes(&items, |loc| {
    Ok(rules::types::check_reside_in_folder(loc, &folder, "Class", is_not))
  })
}

#[uniffi::export]
pub fn ffi_class_check_have_modifier(
  items: Vec<FfiLocatedClass>,
  modifier: String,
  is_not: bool,
) -> Result<FfiRuleResult, ArchestFfiError> {
  eval_ffi_classes(&items, |loc| {
    rules::types::check_have_modifier(loc, &modifier, "Class", is_not)
  })
}

#[uniffi::export]
pub fn ffi_class_check_extend_class(
  items: Vec<FfiLocatedClass>,
  class_name: String,
  is_not: bool,
) -> Result<FfiRuleResult, ArchestFfiError> {
  eval_ffi_classes(&items, |loc| {
    Ok(rules::types::check_extend_type(loc, &class_name, "Class", is_not))
  })
}

#[uniffi::export]
pub fn ffi_class_check_implement_interface(
  items: Vec<FfiLocatedClass>,
  interface_name: String,
  is_not: bool,
) -> Result<FfiRuleResult, ArchestFfiError> {
  eval_ffi_classes(&items, |loc| {
    Ok(rules::types::check_implement_interface(
      loc,
      &interface_name,
      "Class",
      is_not,
    ))
  })
}

#[uniffi::export]
pub fn ffi_class_check_match_name_pattern(
  items: Vec<FfiLocatedClass>,
  pattern: String,
  is_not: bool,
) -> Result<FfiRuleResult, ArchestFfiError> {
  eval_ffi_classes(&items, |loc| {
    rules::types::check_match_name_pattern(loc, &pattern, None, "Class", is_not)
  })
}

#[uniffi::export]
pub fn ffi_class_check_have_max_cyclomatic_complexity(
  items: Vec<FfiLocatedClass>,
  max: i64,
  is_not: bool,
) -> Result<FfiRuleResult, ArchestFfiError> {
  eval_ffi_classes(&items, |loc| {
    Ok(rules::types::check_have_max_cyclomatic_complexity(
      loc,
      max.max(0) as u32,
      "Class",
      is_not,
    ))
  })
}

#[uniffi::export]
pub fn ffi_class_check_have_name_matching_file_name(
  items: Vec<FfiLocatedClass>,
  is_not: bool,
) -> Result<FfiRuleResult, ArchestFfiError> {
  eval_ffi_classes(&items, |loc| {
    Ok(rules::types::check_have_name_matching_file_name(
      loc, "Class", is_not,
    ))
  })
}

// Universal Type rule checks
#[uniffi::export]
pub fn ffi_type_check_reside_in_folder(
  items: Vec<FfiLocatedType>,
  folder: String,
  is_not: bool,
) -> Result<FfiRuleResult, ArchestFfiError> {
  eval_ffi_types(&items, |loc| {
    Ok(rules::types::check_reside_in_folder(loc, &folder, "Type", is_not))
  })
}

#[uniffi::export]
pub fn ffi_type_check_have_modifier(
  items: Vec<FfiLocatedType>,
  modifier: String,
  is_not: bool,
) -> Result<FfiRuleResult, ArchestFfiError> {
  eval_ffi_types(&items, |loc| {
    rules::types::check_have_modifier(loc, &modifier, "Type", is_not)
  })
}

#[uniffi::export]
pub fn ffi_type_check_extend_type(
  items: Vec<FfiLocatedType>,
  base_name: String,
  is_not: bool,
) -> Result<FfiRuleResult, ArchestFfiError> {
  eval_ffi_types(&items, |loc| {
    Ok(rules::types::check_extend_type(loc, &base_name, "Type", is_not))
  })
}

#[uniffi::export]
pub fn ffi_type_check_implement_interface(
  items: Vec<FfiLocatedType>,
  interface_name: String,
  is_not: bool,
) -> Result<FfiRuleResult, ArchestFfiError> {
  eval_ffi_types(&items, |loc| {
    Ok(rules::types::check_implement_interface(
      loc,
      &interface_name,
      "Type",
      is_not,
    ))
  })
}

#[uniffi::export]
pub fn ffi_type_check_match_name_pattern(
  items: Vec<FfiLocatedType>,
  pattern: String,
  is_not: bool,
) -> Result<FfiRuleResult, ArchestFfiError> {
  eval_ffi_types(&items, |loc| {
    rules::types::check_match_name_pattern(loc, &pattern, None, "Type", is_not)
  })
}

#[uniffi::export]
pub fn ffi_type_check_have_max_cyclomatic_complexity(
  items: Vec<FfiLocatedType>,
  max: i64,
  is_not: bool,
) -> Result<FfiRuleResult, ArchestFfiError> {
  eval_ffi_types(&items, |loc| {
    Ok(rules::types::check_have_max_cyclomatic_complexity(
      loc,
      max.max(0) as u32,
      "Type",
      is_not,
    ))
  })
}

#[uniffi::export]
pub fn ffi_type_check_have_name_matching_file_name(
  items: Vec<FfiLocatedType>,
  is_not: bool,
) -> Result<FfiRuleResult, ArchestFfiError> {
  eval_ffi_types(&items, |loc| {
    Ok(rules::types::check_have_name_matching_file_name(
      loc, "Type", is_not,
    ))
  })
}

// Function checks
fn eval_ffi_functions<F>(
  items: &[FfiLocatedFunction],
  f: F,
) -> Result<FfiRuleResult, ArchestFfiError>
where
  F: FnOnce(&[LocatedCallable<'_>]) -> Result<RuleReport, String>,
{
  let pairs: Vec<(&str, CallableDecl)> = items
    .iter()
    .map(|i| (i.file_path.as_str(), ffi_fn_to_decl(&i.function_data)))
    .collect();
  let located: Vec<LocatedCallable<'_>> = pairs
    .iter()
    .map(|(file_path, decl)| LocatedCallable { file_path, decl })
    .collect();
  Ok(f(&located)?.into())
}

#[uniffi::export]
pub fn ffi_function_check_have_modifier(
  items: Vec<FfiLocatedFunction>,
  modifier: String,
  is_not: bool,
) -> Result<FfiRuleResult, ArchestFfiError> {
  eval_ffi_functions(&items, |loc| {
    rules::functions::check_have_modifier(loc, &modifier, is_not)
  })
}

#[uniffi::export]
pub fn ffi_function_check_have_explicit_return_type(
  items: Vec<FfiLocatedFunction>,
  is_not: bool,
) -> Result<FfiRuleResult, ArchestFfiError> {
  eval_ffi_functions(&items, |loc| {
    Ok(rules::functions::check_have_explicit_return_type(loc, is_not))
  })
}

#[uniffi::export]
pub fn ffi_function_check_match_name_pattern(
  items: Vec<FfiLocatedFunction>,
  pattern: String,
  is_not: bool,
) -> Result<FfiRuleResult, ArchestFfiError> {
  eval_ffi_functions(&items, |loc| {
    rules::functions::check_match_name_pattern(loc, &pattern, None, is_not)
  })
}

#[uniffi::export]
pub fn ffi_function_check_have_max_cyclomatic_complexity(
  items: Vec<FfiLocatedFunction>,
  max: i64,
  is_not: bool,
) -> Result<FfiRuleResult, ArchestFfiError> {
  eval_ffi_functions(&items, |loc| {
    Ok(rules::functions::check_have_max_cyclomatic_complexity(
      loc,
      max.max(0) as u32,
      is_not,
    ))
  })
}

#[uniffi::export]
pub fn ffi_function_check_have_min_maintainability_index(
  items: Vec<FfiLocatedFunction>,
  min: i64,
  is_not: bool,
) -> Result<FfiRuleResult, ArchestFfiError> {
  eval_ffi_functions(&items, |loc| {
    Ok(rules::functions::check_have_min_maintainability_index(
      loc,
      min.max(0) as u32,
      is_not,
    ))
  })
}

#[uniffi::export]
pub fn ffi_function_check_have_name_matching_file_name(
  items: Vec<FfiLocatedFunction>,
  is_not: bool,
) -> Result<FfiRuleResult, ArchestFfiError> {
  eval_ffi_functions(&items, |loc| {
    Ok(rules::functions::check_have_name_matching_file_name(
      loc, is_not,
    ))
  })
}

// Property checks
#[uniffi::export]
pub fn ffi_property_check_be_readonly(
  items: Vec<FfiLocatedProperty>,
  is_not: bool,
) -> FfiRuleResult {
  let pairs: Vec<(&str, FieldDecl)> = items
    .iter()
    .map(|i| (i.file_path.as_str(), ffi_prop_to_decl(&i.property_data)))
    .collect();
  let located: Vec<LocatedField<'_>> = pairs
    .iter()
    .map(|(file_path, decl)| LocatedField { file_path, decl })
    .collect();
  rules::properties::check_be_readonly(&located, is_not).into()
}

// Slice checks
fn with_ffi_slices<F>(
  slices: &FfiLocatedSlices,
  f: F,
) -> Result<FfiRuleResult, ArchestFfiError>
where
  F: FnOnce(&LocatedSlices<'_>) -> RuleReport,
{
  let matcher = archest_engine::paths::compile_slice_pattern(&slices.pattern)?;
  let owned_groups: Vec<(String, Vec<FileNode>)> = slices
    .groups
    .iter()
    .map(|g| {
      (
        g.slice_id.clone(),
        g.files.iter().map(ffi_file_to_node).collect(),
      )
    })
    .collect();
  let slice_ids: BTreeSet<String> = slices.slice_ids.iter().cloned().collect();
  let mut slice_files: BTreeMap<String, Vec<&FileNode>> = BTreeMap::new();
  for (id, nodes) in &owned_groups {
    slice_files.insert(id.clone(), nodes.iter().collect());
  }
  let located = LocatedSlices {
    matcher,
    slice_ids,
    slice_files,
  };
  Ok(f(&located).into())
}

#[uniffi::export]
pub fn ffi_slice_check_be_free_of_cycles(
  slices: FfiLocatedSlices,
  is_not: bool,
) -> Result<FfiRuleResult, ArchestFfiError> {
  with_ffi_slices(&slices, |loc| {
    rules::slices::check_be_free_of_cycles(loc, is_not)
  })
}

#[uniffi::export]
pub fn ffi_slice_check_have_max_distance_from_main_sequence(
  slices: FfiLocatedSlices,
  max: f64,
  is_not: bool,
) -> Result<FfiRuleResult, ArchestFfiError> {
  with_ffi_slices(&slices, |loc| {
    rules::slices::check_have_max_distance_from_main_sequence(loc, max, is_not)
  })
}

#[uniffi::export]
pub fn ffi_check_layered_architecture_on_files(
  files: Vec<FfiFileData>,
  layers: Vec<FfiLayerDef>,
  constraints: Vec<FfiLayerConstraint>,
) -> Result<FfiRuleResult, ArchestFfiError> {
  let nodes: Vec<FileNode> = files.iter().map(ffi_file_to_node).collect();
  let spec = build_layer_spec(layers, constraints);
  Ok(rules::layers::check_layered_architecture(&nodes, &spec)?.into())
}

uniffi::setup_scaffolding!();
