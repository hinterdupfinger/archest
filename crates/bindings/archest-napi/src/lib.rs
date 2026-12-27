#![deny(clippy::all)]

use std::path::Path;

use archest_engine::locators::{
  self, ItemIndexRef, LocatedCallable, LocatedField, LocatedType,
};
use archest_engine::rules;
use archest_engine::EngineProject;
use archest_ir::{
  CallableDecl, ClassData, CodeMetrics, FieldDecl, FileData, FileNode, FileQuery, FunctionData,
  FunctionQuery, LayeredArchitectureSpec, Modifier, ProjectData, ProjectIr, PropertyData,
  PropertyQuery, RuleReport, SourceSpan, TypeData, TypeDecl, TypeKind, TypeQuery, VirtualFile,
  Visibility,
};
use napi_derive::napi;
use serde::Deserialize;

#[napi(object)]
pub struct NapiRuleResult {
  pub pass: bool,
  pub message: String,
}

impl From<RuleReport> for NapiRuleResult {
  fn from(res: RuleReport) -> Self {
    Self {
      pass: res.pass,
      message: res.message,
    }
  }
}

#[napi(object)]
#[derive(Clone, Copy)]
pub struct NapiItemRef {
  pub file_idx: u32,
  pub item_idx: u32,
  pub dto_idx: u32,
}

impl From<ItemIndexRef> for NapiItemRef {
  fn from(r: ItemIndexRef) -> Self {
    Self {
      file_idx: r.file_idx,
      item_idx: r.item_idx,
      dto_idx: r.dto_idx,
    }
  }
}

#[napi(object)]
pub struct NapiVirtualFile {
  pub path: String,
  pub content: String,
}

#[napi(object)]
pub struct NapiParseTsConfigOptions {
  pub ts_config_file_path: Option<String>,
  pub cwd: String,
  pub include: Option<Vec<String>>,
  pub exclude: Option<Vec<String>>,
}

fn to_napi_err(msg: String) -> napi::Error {
  napi::Error::from_reason(msg)
}

#[napi]
pub struct ArchestProject {
  engine: EngineProject,
}

#[napi]
impl ArchestProject {
  #[napi(factory)]
  pub fn parse(files: Vec<String>) -> Self {
    Self {
      engine: EngineProject::parse_files(&files),
    }
  }

  #[napi(factory)]
  pub fn parse_ts_config(options: NapiParseTsConfigOptions) -> napi::Result<Self> {
    let engine = EngineProject::parse_tsconfig(
      options.ts_config_file_path.as_deref(),
      Path::new(&options.cwd),
      options.include.as_deref(),
      options.exclude.as_deref(),
    )
    .map_err(to_napi_err)?;
    Ok(Self { engine })
  }

  #[napi(factory)]
  pub fn from_sources(sources: Vec<NapiVirtualFile>, project_root: Option<String>) -> Self {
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

  #[napi(factory)]
  pub fn parse_mock(project_data_json: String) -> napi::Result<Self> {
    let project_data: ProjectData = serde_json::from_str(&project_data_json)
      .map_err(|err| to_napi_err(format!("Invalid mock ProjectData JSON: {err}")))?;
    Ok(Self {
      engine: EngineProject::from_project_data(project_data),
    })
  }

  #[napi]
  pub fn project_data(&self) -> napi::Result<String> {
    let dto = self.engine.to_project_data();
    serde_json::to_string(&dto)
      .map_err(|err| to_napi_err(format!("Failed to serialize ProjectData: {err}")))
  }

  // -------------------------------------------------------------------------
  // Zero-copy index locators against in-memory `EngineProject`
  // -------------------------------------------------------------------------

  #[napi]
  pub fn locate_file_indices(&self, query_json: Option<String>) -> napi::Result<Vec<u32>> {
    match query_json {
      None => Ok((0..self.engine.ir.files.len() as u32).collect()),
      Some(json) => {
        let query: FileQuery =
          serde_json::from_str(&json).map_err(|e| to_napi_err(e.to_string()))?;
        locators::locate_file_indices(&self.engine.ir, &query).map_err(to_napi_err)
      }
    }
  }

  #[napi]
  pub fn locate_class_refs(&self, query_json: Option<String>) -> napi::Result<Vec<NapiItemRef>> {
    let mut query: TypeQuery = match query_json {
      None => TypeQuery::default(),
      Some(json) => serde_json::from_str(&json).map_err(|e| to_napi_err(e.to_string()))?,
    };
    query.classes_only = true;
    let refs = locators::locate_type_refs(&self.engine.ir, &query).map_err(to_napi_err)?;
    Ok(refs.into_iter().map(NapiItemRef::from).collect())
  }

  #[napi]
  pub fn locate_type_refs(&self, query_json: Option<String>) -> napi::Result<Vec<NapiItemRef>> {
    let mut query: TypeQuery = match query_json {
      None => TypeQuery::default(),
      Some(json) => serde_json::from_str(&json).map_err(|e| to_napi_err(e.to_string()))?,
    };
    query.classes_only = false;
    let refs = locators::locate_type_refs(&self.engine.ir, &query).map_err(to_napi_err)?;
    Ok(refs.into_iter().map(NapiItemRef::from).collect())
  }

  #[napi]
  pub fn locate_function_refs(
    &self,
    query_json: Option<String>,
  ) -> napi::Result<Vec<NapiItemRef>> {
    let query: FunctionQuery = match query_json {
      None => FunctionQuery::default(),
      Some(json) => serde_json::from_str(&json).map_err(|e| to_napi_err(e.to_string()))?,
    };
    let refs = locators::locate_function_refs(&self.engine.ir, &query).map_err(to_napi_err)?;
    Ok(refs.into_iter().map(NapiItemRef::from).collect())
  }

  #[napi]
  pub fn locate_property_refs(
    &self,
    query_json: Option<String>,
  ) -> napi::Result<Vec<NapiItemRef>> {
    let query: PropertyQuery = match query_json {
      None => PropertyQuery::default(),
      Some(json) => serde_json::from_str(&json).map_err(|e| to_napi_err(e.to_string()))?,
    };
    let refs = locators::locate_property_refs(&self.engine.ir, &query).map_err(to_napi_err)?;
    Ok(refs.into_iter().map(NapiItemRef::from).collect())
  }

  #[napi]
  pub fn locate_slice_ids(&self, pattern: String) -> napi::Result<Vec<String>> {
    let slices = locators::locate_slices(&self.engine.ir, &pattern).map_err(to_napi_err)?;
    Ok(slices.slice_ids.into_iter().collect())
  }

  // -------------------------------------------------------------------------
  // Zero-copy native rule checks against in-memory `EngineProject`
  // -------------------------------------------------------------------------

  #[napi]
  pub fn check_file_cycles(&self, locator_files: Vec<String>, is_not: bool) -> NapiRuleResult {
    self
      .engine
      .check_file_cycles_for_paths(&locator_files, is_not)
      .into()
  }

  #[napi]
  pub fn check_file_cycles_indices(
    &self,
    file_indices: Vec<u32>,
    is_not: bool,
  ) -> NapiRuleResult {
    let refs = self.resolve_files(&file_indices);
    rules::files::check_be_free_of_cycles(&refs, is_not).into()
  }

  #[napi]
  pub fn check_files_depend_on_folder(
    &self,
    file_indices: Vec<u32>,
    target_folder: String,
    is_not: bool,
  ) -> NapiRuleResult {
    let refs = self.resolve_files(&file_indices);
    rules::files::check_depend_on_files_in_folder(&refs, &target_folder, is_not).into()
  }

  #[napi]
  pub fn check_files_depend_on_external(
    &self,
    file_indices: Vec<u32>,
    pattern: String,
    display_label: String,
    is_not: bool,
  ) -> napi::Result<NapiRuleResult> {
    let refs = self.resolve_files(&file_indices);
    rules::files::check_depend_on_external_module(&refs, &pattern, Some(&display_label), is_not)
      .map(Into::into)
      .map_err(to_napi_err)
  }

  #[napi]
  pub fn check_files_match_name(
    &self,
    file_indices: Vec<u32>,
    pattern: String,
    display_label: String,
    is_not: bool,
  ) -> napi::Result<NapiRuleResult> {
    let refs = self.resolve_files(&file_indices);
    rules::files::check_match_name_pattern(&refs, &pattern, Some(&display_label), is_not)
      .map(Into::into)
      .map_err(to_napi_err)
  }

  #[napi]
  pub fn check_files_max_complexity(
    &self,
    file_indices: Vec<u32>,
    max: u32,
    is_not: bool,
  ) -> NapiRuleResult {
    let refs = self.resolve_files(&file_indices);
    rules::files::check_have_max_cyclomatic_complexity(&refs, max, is_not).into()
  }

  #[napi]
  pub fn check_files_min_mi(
    &self,
    file_indices: Vec<u32>,
    min: u32,
    is_not: bool,
  ) -> NapiRuleResult {
    let refs = self.resolve_files(&file_indices);
    rules::files::check_have_min_maintainability_index(&refs, min, is_not).into()
  }

  #[napi]
  pub fn check_files_max_exports(
    &self,
    file_indices: Vec<u32>,
    max: u32,
    is_not: bool,
  ) -> NapiRuleResult {
    let refs = self.resolve_files(&file_indices);
    rules::files::check_have_max_exported_functions(&refs, max, is_not).into()
  }

  #[napi]
  pub fn check_types_reside_in_folder(
    &self,
    refs: Vec<NapiItemRef>,
    label: String,
    target_folder: String,
    is_not: bool,
  ) -> NapiRuleResult {
    let located = self.resolve_types(&refs);
    rules::types::check_reside_in_folder(&located, &target_folder, &label, is_not).into()
  }

  #[napi]
  pub fn check_types_have_modifier(
    &self,
    refs: Vec<NapiItemRef>,
    label: String,
    modifier: String,
    is_not: bool,
  ) -> napi::Result<NapiRuleResult> {
    let located = self.resolve_types(&refs);
    rules::types::check_have_modifier(&located, &modifier, &label, is_not)
      .map(Into::into)
      .map_err(to_napi_err)
  }

  #[napi]
  pub fn check_types_extend(
    &self,
    refs: Vec<NapiItemRef>,
    label: String,
    base_name: String,
    is_not: bool,
  ) -> NapiRuleResult {
    let located = self.resolve_types(&refs);
    rules::types::check_extend_type(&located, &base_name, &label, is_not).into()
  }

  #[napi]
  pub fn check_types_implement(
    &self,
    refs: Vec<NapiItemRef>,
    label: String,
    interface_name: String,
    is_not: bool,
  ) -> NapiRuleResult {
    let located = self.resolve_types(&refs);
    rules::types::check_implement_interface(&located, &interface_name, &label, is_not).into()
  }

  #[napi]
  pub fn check_types_match_name(
    &self,
    refs: Vec<NapiItemRef>,
    label: String,
    pattern: String,
    display_label: String,
    is_not: bool,
  ) -> napi::Result<NapiRuleResult> {
    let located = self.resolve_types(&refs);
    rules::types::check_match_name_pattern(&located, &pattern, Some(&display_label), &label, is_not)
      .map(Into::into)
      .map_err(to_napi_err)
  }

  #[napi]
  pub fn check_types_max_complexity(
    &self,
    refs: Vec<NapiItemRef>,
    label: String,
    max: u32,
    is_not: bool,
  ) -> NapiRuleResult {
    let located = self.resolve_types(&refs);
    rules::types::check_have_max_cyclomatic_complexity(&located, max, &label, is_not).into()
  }

  #[napi]
  pub fn check_types_name_matching_file(
    &self,
    refs: Vec<NapiItemRef>,
    label: String,
    is_not: bool,
  ) -> NapiRuleResult {
    let located = self.resolve_types(&refs);
    rules::types::check_have_name_matching_file_name(&located, &label, is_not).into()
  }

  #[napi]
  pub fn check_functions_have_modifier(
    &self,
    refs: Vec<NapiItemRef>,
    modifier: String,
    is_not: bool,
  ) -> napi::Result<NapiRuleResult> {
    let located = self.resolve_functions(&refs);
    rules::functions::check_have_modifier(&located, &modifier, is_not)
      .map(Into::into)
      .map_err(to_napi_err)
  }

  #[napi]
  pub fn check_functions_explicit_return_type(
    &self,
    refs: Vec<NapiItemRef>,
    is_not: bool,
  ) -> NapiRuleResult {
    let located = self.resolve_functions(&refs);
    rules::functions::check_have_explicit_return_type(&located, is_not).into()
  }

  #[napi]
  pub fn check_functions_match_name(
    &self,
    refs: Vec<NapiItemRef>,
    pattern: String,
    display_label: String,
    is_not: bool,
  ) -> napi::Result<NapiRuleResult> {
    let located = self.resolve_functions(&refs);
    rules::functions::check_match_name_pattern(&located, &pattern, Some(&display_label), is_not)
      .map(Into::into)
      .map_err(to_napi_err)
  }

  #[napi]
  pub fn check_functions_max_complexity(
    &self,
    refs: Vec<NapiItemRef>,
    max: u32,
    is_not: bool,
  ) -> NapiRuleResult {
    let located = self.resolve_functions(&refs);
    rules::functions::check_have_max_cyclomatic_complexity(&located, max, is_not).into()
  }

  #[napi]
  pub fn check_functions_min_mi(
    &self,
    refs: Vec<NapiItemRef>,
    min: u32,
    is_not: bool,
  ) -> NapiRuleResult {
    let located = self.resolve_functions(&refs);
    rules::functions::check_have_min_maintainability_index(&located, min, is_not).into()
  }

  #[napi]
  pub fn check_functions_name_matching_file(
    &self,
    refs: Vec<NapiItemRef>,
    is_not: bool,
  ) -> NapiRuleResult {
    let located = self.resolve_functions(&refs);
    rules::functions::check_have_name_matching_file_name(&located, is_not).into()
  }

  #[napi]
  pub fn check_properties_be_readonly(
    &self,
    refs: Vec<NapiItemRef>,
    is_not: bool,
  ) -> NapiRuleResult {
    let located = self.resolve_properties(&refs);
    rules::properties::check_be_readonly(&located, is_not).into()
  }

  #[napi]
  pub fn check_slice_cycles(
    &self,
    pattern: String,
    is_not: bool,
  ) -> napi::Result<NapiRuleResult> {
    let slices = locators::locate_slices(&self.engine.ir, &pattern).map_err(to_napi_err)?;
    Ok(rules::slices::check_be_free_of_cycles(&slices, is_not).into())
  }

  #[napi]
  pub fn check_slice_max_distance(
    &self,
    pattern: String,
    max: f64,
    is_not: bool,
  ) -> napi::Result<NapiRuleResult> {
    let slices = locators::locate_slices(&self.engine.ir, &pattern).map_err(to_napi_err)?;
    Ok(rules::slices::check_have_max_distance_from_main_sequence(&slices, max, is_not).into())
  }

  #[napi]
  pub fn check_layered_architecture(&self, spec_json: String) -> napi::Result<NapiRuleResult> {
    let spec: LayeredArchitectureSpec =
      serde_json::from_str(&spec_json).map_err(|e| to_napi_err(e.to_string()))?;
    rules::layers::check_layered_architecture(&self.engine.ir.files, &spec)
      .map(Into::into)
      .map_err(to_napi_err)
  }
}

impl ArchestProject {
  fn resolve_files(&self, indices: &[u32]) -> Vec<&FileNode> {
    indices
      .iter()
      .filter_map(|&idx| self.engine.ir.files.get(idx as usize))
      .collect()
  }

  fn resolve_types(&self, refs: &[NapiItemRef]) -> Vec<LocatedType<'_>> {
    refs
      .iter()
      .filter_map(|r| {
        let file = self.engine.ir.files.get(r.file_idx as usize)?;
        let decl = file.types.get(r.item_idx as usize)?;
        Some(LocatedType {
          file_path: file.path.as_str(),
          decl,
        })
      })
      .collect()
  }

  fn resolve_functions(&self, refs: &[NapiItemRef]) -> Vec<LocatedCallable<'_>> {
    refs
      .iter()
      .filter_map(|r| {
        let file = self.engine.ir.files.get(r.file_idx as usize)?;
        let decl = file.callables.get(r.item_idx as usize)?;
        Some(LocatedCallable {
          file_path: file.path.as_str(),
          decl,
        })
      })
      .collect()
  }

  fn resolve_properties(&self, refs: &[NapiItemRef]) -> Vec<LocatedField<'_>> {
    refs
      .iter()
      .filter_map(|r| {
        let file = self.engine.ir.files.get(r.file_idx as usize)?;
        let decl = file.fields.get(r.item_idx as usize)?;
        Some(LocatedField {
          file_path: file.path.as_str(),
          decl,
        })
      })
      .collect()
  }
}

// ===========================================================================
// Stateless Engine Evaluators (powering both `parseProject` and standalone DTO unit tests)
// ===========================================================================

#[derive(Deserialize)]
struct LocatedClassDto {
  #[serde(flatten)]
  data: ClassData,
  #[serde(rename = "_filePath", default)]
  file_path: String,
}

#[derive(Deserialize)]
struct LocatedTypeDto {
  #[serde(flatten)]
  data: TypeData,
  #[serde(rename = "_filePath", default)]
  file_path: String,
}

#[derive(Deserialize)]
struct LocatedFunctionDto {
  #[serde(flatten)]
  data: FunctionData,
  #[serde(rename = "_filePath", default)]
  file_path: String,
}

#[derive(Deserialize)]
struct LocatedPropertyDto {
  #[serde(flatten)]
  data: PropertyData,
  #[serde(rename = "_filePath", default)]
  file_path: String,
}

fn class_dto_to_decl(c: &ClassData) -> TypeDecl {
  let mut modifiers = std::collections::BTreeSet::new();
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
    is_top_level: true,
    visibility: if c.is_exported {
      Visibility::Public
    } else {
      Visibility::Private
    },
    modifiers,
    extends: c.extends.clone().into_iter().collect(),
    implements: c.implements.clone(),
    annotations: c.decorators.clone(),
    metrics: CodeMetrics {
      cyclomatic_complexity: c.cyclomatic_complexity,
      maintainability_index: c.maintainability_index,
    },
    span: SourceSpan::default(),
  }
}

fn type_dto_to_decl(t: &TypeData) -> TypeDecl {
  let mut modifiers = std::collections::BTreeSet::new();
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
  let extends = if !t.supertypes.is_empty() {
    t.supertypes.clone()
  } else {
    t.extends.clone().into_iter().collect()
  };
  TypeDecl {
    name: t.name.clone(),
    kind,
    is_class_like: kind == TypeKind::Class,
    is_top_level: t.is_top_level,
    visibility: if t.is_exported {
      Visibility::Public
    } else {
      Visibility::Private
    },
    modifiers,
    extends,
    implements: t.implements.clone(),
    annotations: t.decorators.clone(),
    metrics: CodeMetrics {
      cyclomatic_complexity: t.cyclomatic_complexity,
      maintainability_index: t.maintainability_index,
    },
    span: SourceSpan::default(),
  }
}

fn fn_dto_to_decl(f: &FunctionData) -> CallableDecl {
  let mut modifiers = std::collections::BTreeSet::new();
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
      cyclomatic_complexity: f.cyclomatic_complexity,
      maintainability_index: f.maintainability_index,
    },
    span: SourceSpan::default(),
  }
}

fn prop_dto_to_decl(p: &PropertyData) -> FieldDecl {
  let mut modifiers = std::collections::BTreeSet::new();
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

fn parse_files_json_to_ir(files_json: &str) -> napi::Result<ProjectIr> {
  let files: Vec<FileData> =
    serde_json::from_str(files_json).map_err(|e| to_napi_err(e.to_string()))?;
  Ok(ProjectIr::from(ProjectData {
    files,
    project_root: None,
  }))
}

#[napi]
pub fn native_locate_files_indices(
  files_json: String,
  project_root: Option<String>,
  query_json: String,
) -> napi::Result<Vec<u32>> {
  let files: Vec<FileData> =
    serde_json::from_str(&files_json).map_err(|e| to_napi_err(e.to_string()))?;
  let query: FileQuery =
    serde_json::from_str(&query_json).map_err(|e| to_napi_err(e.to_string()))?;
  let ir = ProjectIr::from(ProjectData {
    files,
    project_root,
  });
  locators::locate_file_indices(&ir, &query).map_err(to_napi_err)
}

#[napi]
pub fn native_locate_classes_indices(
  classes_json: String,
  project_root: Option<String>,
  query_json: String,
) -> napi::Result<Vec<u32>> {
  let dtos: Vec<LocatedClassDto> =
    serde_json::from_str(&classes_json).map_err(|e| to_napi_err(e.to_string()))?;
  let mut query: TypeQuery =
    serde_json::from_str(&query_json).map_err(|e| to_napi_err(e.to_string()))?;
  query.classes_only = true;

  let decls: Vec<(String, TypeDecl)> = dtos
    .iter()
    .map(|d| (d.file_path.clone(), class_dto_to_decl(&d.data)))
    .collect();

  // Build synthetic per-item FileNodes so indices map 1:1 even when a file defines multiple classes
  let ir = ProjectIr {
    project_root,
    files: decls
      .into_iter()
      .enumerate()
      .map(|(idx, (path, mut decl))| {
        decl.annotations.push(format!("__idx_{idx}"));
        FileNode {
          path,
          types: vec![decl],
          ..Default::default()
        }
      })
      .collect(),
  };

  let matched = locators::locate_types(&ir, &query).map_err(to_napi_err)?;
  let mut indices = Vec::with_capacity(matched.len());
  for item in matched {
    if let Some(tag) = item
      .decl
      .annotations
      .iter()
      .find_map(|a| a.strip_prefix("__idx_"))
    {
      if let Ok(i) = tag.parse::<u32>() {
        indices.push(i);
      }
    }
  }
  Ok(indices)
}

#[napi]
pub fn native_locate_types_indices(
  types_json: String,
  project_root: Option<String>,
  query_json: String,
) -> napi::Result<Vec<u32>> {
  let dtos: Vec<LocatedTypeDto> =
    serde_json::from_str(&types_json).map_err(|e| to_napi_err(e.to_string()))?;
  let mut query: TypeQuery =
    serde_json::from_str(&query_json).map_err(|e| to_napi_err(e.to_string()))?;
  query.classes_only = false;

  let decls: Vec<(String, TypeDecl)> = dtos
    .iter()
    .map(|d| (d.file_path.clone(), type_dto_to_decl(&d.data)))
    .collect();

  let ir = ProjectIr {
    project_root,
    files: decls
      .into_iter()
      .enumerate()
      .map(|(idx, (path, mut decl))| {
        decl.annotations.push(format!("__idx_{idx}"));
        FileNode {
          path,
          types: vec![decl],
          ..Default::default()
        }
      })
      .collect(),
  };

  let matched = locators::locate_types(&ir, &query).map_err(to_napi_err)?;
  let mut indices = Vec::with_capacity(matched.len());
  for item in matched {
    if let Some(tag) = item
      .decl
      .annotations
      .iter()
      .find_map(|a| a.strip_prefix("__idx_"))
    {
      if let Ok(i) = tag.parse::<u32>() {
        indices.push(i);
      }
    }
  }
  Ok(indices)
}

#[napi]
pub fn native_locate_functions_indices(
  functions_json: String,
  project_root: Option<String>,
  query_json: String,
) -> napi::Result<Vec<u32>> {
  let dtos: Vec<LocatedFunctionDto> =
    serde_json::from_str(&functions_json).map_err(|e| to_napi_err(e.to_string()))?;
  let query: FunctionQuery =
    serde_json::from_str(&query_json).map_err(|e| to_napi_err(e.to_string()))?;

  let ir = ProjectIr {
    project_root,
    files: dtos
      .iter()
      .enumerate()
      .map(|(idx, d)| {
        let mut decl = fn_dto_to_decl(&d.data);
        decl.annotations.push(format!("__idx_{idx}"));
        FileNode {
          path: d.file_path.clone(),
          callables: vec![decl],
          ..Default::default()
        }
      })
      .collect(),
  };

  let matched = locators::locate_functions(&ir, &query).map_err(to_napi_err)?;
  let mut indices = Vec::with_capacity(matched.len());
  for item in matched {
    if let Some(tag) = item
      .decl
      .annotations
      .iter()
      .find_map(|a| a.strip_prefix("__idx_"))
    {
      if let Ok(i) = tag.parse::<u32>() {
        indices.push(i);
      }
    }
  }
  Ok(indices)
}

#[napi]
pub fn native_locate_properties_indices(
  properties_json: String,
  project_root: Option<String>,
  query_json: String,
) -> napi::Result<Vec<u32>> {
  let dtos: Vec<LocatedPropertyDto> =
    serde_json::from_str(&properties_json).map_err(|e| to_napi_err(e.to_string()))?;
  let query: PropertyQuery =
    serde_json::from_str(&query_json).map_err(|e| to_napi_err(e.to_string()))?;

  let ir = ProjectIr {
    project_root,
    files: dtos
      .iter()
      .enumerate()
      .map(|(idx, d)| {
        let mut decl = prop_dto_to_decl(&d.data);
        decl.annotations.push(format!("__idx_{idx}"));
        FileNode {
          path: d.file_path.clone(),
          fields: vec![decl],
          ..Default::default()
        }
      })
      .collect(),
  };

  let matched = locators::locate_properties(&ir, &query).map_err(to_napi_err)?;
  let mut indices = Vec::with_capacity(matched.len());
  for item in matched {
    if let Some(tag) = item
      .decl
      .annotations
      .iter()
      .find_map(|a| a.strip_prefix("__idx_"))
    {
      if let Ok(i) = tag.parse::<u32>() {
        indices.push(i);
      }
    }
  }
  Ok(indices)
}

// ---------------------------------------------------------------------------
// File Rule Exports
// ---------------------------------------------------------------------------

#[napi]
pub fn native_file_check_depend_on_files_in_folder(
  files_json: String,
  target_folder: String,
  is_not: bool,
) -> napi::Result<NapiRuleResult> {
  let ir = parse_files_json_to_ir(&files_json)?;
  let refs: Vec<&FileNode> = ir.files.iter().collect();
  Ok(rules::files::check_depend_on_files_in_folder(&refs, &target_folder, is_not).into())
}

#[napi]
pub fn native_file_check_depend_on_external_module(
  files_json: String,
  pattern: String,
  display_label: String,
  is_not: bool,
) -> napi::Result<NapiRuleResult> {
  let ir = parse_files_json_to_ir(&files_json)?;
  let refs: Vec<&FileNode> = ir.files.iter().collect();
  rules::files::check_depend_on_external_module(&refs, &pattern, Some(&display_label), is_not)
    .map(Into::into)
    .map_err(to_napi_err)
}

#[napi]
pub fn native_file_check_match_name_pattern(
  files_json: String,
  pattern: String,
  display_label: String,
  is_not: bool,
) -> napi::Result<NapiRuleResult> {
  let ir = parse_files_json_to_ir(&files_json)?;
  let refs: Vec<&FileNode> = ir.files.iter().collect();
  rules::files::check_match_name_pattern(&refs, &pattern, Some(&display_label), is_not)
    .map(Into::into)
    .map_err(to_napi_err)
}

#[napi]
pub fn native_file_check_have_max_cyclomatic_complexity(
  files_json: String,
  max: u32,
  is_not: bool,
) -> napi::Result<NapiRuleResult> {
  let ir = parse_files_json_to_ir(&files_json)?;
  let refs: Vec<&FileNode> = ir.files.iter().collect();
  Ok(rules::files::check_have_max_cyclomatic_complexity(&refs, max, is_not).into())
}

#[napi]
pub fn native_file_check_have_min_maintainability_index(
  files_json: String,
  min: u32,
  is_not: bool,
) -> napi::Result<NapiRuleResult> {
  let ir = parse_files_json_to_ir(&files_json)?;
  let refs: Vec<&FileNode> = ir.files.iter().collect();
  Ok(rules::files::check_have_min_maintainability_index(&refs, min, is_not).into())
}

#[napi]
pub fn native_file_check_have_max_exported_functions(
  files_json: String,
  max: u32,
  is_not: bool,
) -> napi::Result<NapiRuleResult> {
  let ir = parse_files_json_to_ir(&files_json)?;
  let refs: Vec<&FileNode> = ir.files.iter().collect();
  Ok(rules::files::check_have_max_exported_functions(&refs, max, is_not).into())
}

// ---------------------------------------------------------------------------
// Type / Class Rule Exports
// ---------------------------------------------------------------------------

fn with_located_types<F>(
  items_json: &str,
  is_class_dto: bool,
  eval: F,
) -> napi::Result<NapiRuleResult>
where
  F: FnOnce(&[LocatedType<'_>]) -> Result<RuleReport, String>,
{
  let pairs: Vec<(String, TypeDecl)> = if is_class_dto {
    let dtos: Vec<LocatedClassDto> =
      serde_json::from_str(items_json).map_err(|e| to_napi_err(e.to_string()))?;
    dtos
      .iter()
      .map(|d| (d.file_path.clone(), class_dto_to_decl(&d.data)))
      .collect()
  } else {
    let dtos: Vec<LocatedTypeDto> =
      serde_json::from_str(items_json).map_err(|e| to_napi_err(e.to_string()))?;
    dtos
      .iter()
      .map(|d| (d.file_path.clone(), type_dto_to_decl(&d.data)))
      .collect()
  };

  let located: Vec<LocatedType<'_>> = pairs
    .iter()
    .map(|(path, decl)| LocatedType {
      file_path: path.as_str(),
      decl,
    })
    .collect();

  eval(&located).map(Into::into).map_err(to_napi_err)
}

#[napi]
pub fn native_type_check_reside_in_folder(
  items_json: String,
  is_class_dto: bool,
  label: String,
  target_folder: String,
  is_not: bool,
) -> napi::Result<NapiRuleResult> {
  with_located_types(&items_json, is_class_dto, |located| {
    Ok(rules::types::check_reside_in_folder(
      located,
      &target_folder,
      &label,
      is_not,
    ))
  })
}

#[napi]
pub fn native_type_check_have_modifier(
  items_json: String,
  is_class_dto: bool,
  label: String,
  modifier: String,
  is_not: bool,
) -> napi::Result<NapiRuleResult> {
  with_located_types(&items_json, is_class_dto, |located| {
    rules::types::check_have_modifier(located, &modifier, &label, is_not)
  })
}

#[napi]
pub fn native_type_check_extend(
  items_json: String,
  is_class_dto: bool,
  label: String,
  base_name: String,
  is_not: bool,
) -> napi::Result<NapiRuleResult> {
  with_located_types(&items_json, is_class_dto, |located| {
    Ok(rules::types::check_extend_type(
      located, &base_name, &label, is_not,
    ))
  })
}

#[napi]
pub fn native_type_check_implement_interface(
  items_json: String,
  is_class_dto: bool,
  label: String,
  interface_name: String,
  is_not: bool,
) -> napi::Result<NapiRuleResult> {
  with_located_types(&items_json, is_class_dto, |located| {
    Ok(rules::types::check_implement_interface(
      located,
      &interface_name,
      &label,
      is_not,
    ))
  })
}

#[napi]
pub fn native_type_check_match_name_pattern(
  items_json: String,
  is_class_dto: bool,
  label: String,
  pattern: String,
  display_label: String,
  is_not: bool,
) -> napi::Result<NapiRuleResult> {
  with_located_types(&items_json, is_class_dto, |located| {
    rules::types::check_match_name_pattern(located, &pattern, Some(&display_label), &label, is_not)
  })
}

#[napi]
pub fn native_type_check_have_max_cyclomatic_complexity(
  items_json: String,
  is_class_dto: bool,
  label: String,
  max: u32,
  is_not: bool,
) -> napi::Result<NapiRuleResult> {
  with_located_types(&items_json, is_class_dto, |located| {
    Ok(rules::types::check_have_max_cyclomatic_complexity(
      located, max, &label, is_not,
    ))
  })
}

#[napi]
pub fn native_type_check_have_name_matching_file_name(
  items_json: String,
  is_class_dto: bool,
  label: String,
  is_not: bool,
) -> napi::Result<NapiRuleResult> {
  with_located_types(&items_json, is_class_dto, |located| {
    Ok(rules::types::check_have_name_matching_file_name(
      located, &label, is_not,
    ))
  })
}

// ---------------------------------------------------------------------------
// Function & Property & Slice & Layer Rule Exports
// ---------------------------------------------------------------------------

fn with_located_functions<F>(items_json: &str, eval: F) -> napi::Result<NapiRuleResult>
where
  F: FnOnce(&[LocatedCallable<'_>]) -> Result<RuleReport, String>,
{
  let dtos: Vec<LocatedFunctionDto> =
    serde_json::from_str(items_json).map_err(|e| to_napi_err(e.to_string()))?;
  let pairs: Vec<(String, CallableDecl)> = dtos
    .iter()
    .map(|d| (d.file_path.clone(), fn_dto_to_decl(&d.data)))
    .collect();
  let located: Vec<LocatedCallable<'_>> = pairs
    .iter()
    .map(|(path, decl)| LocatedCallable {
      file_path: path.as_str(),
      decl,
    })
    .collect();
  eval(&located).map(Into::into).map_err(to_napi_err)
}

#[napi]
pub fn native_function_check_have_modifier(
  items_json: String,
  modifier: String,
  is_not: bool,
) -> napi::Result<NapiRuleResult> {
  with_located_functions(&items_json, |located| {
    rules::functions::check_have_modifier(located, &modifier, is_not)
  })
}

#[napi]
pub fn native_function_check_have_explicit_return_type(
  items_json: String,
  is_not: bool,
) -> napi::Result<NapiRuleResult> {
  with_located_functions(&items_json, |located| {
    Ok(rules::functions::check_have_explicit_return_type(
      located, is_not,
    ))
  })
}

#[napi]
pub fn native_function_check_match_name_pattern(
  items_json: String,
  pattern: String,
  display_label: String,
  is_not: bool,
) -> napi::Result<NapiRuleResult> {
  with_located_functions(&items_json, |located| {
    rules::functions::check_match_name_pattern(located, &pattern, Some(&display_label), is_not)
  })
}

#[napi]
pub fn native_function_check_have_max_cyclomatic_complexity(
  items_json: String,
  max: u32,
  is_not: bool,
) -> napi::Result<NapiRuleResult> {
  with_located_functions(&items_json, |located| {
    Ok(rules::functions::check_have_max_cyclomatic_complexity(
      located, max, is_not,
    ))
  })
}

#[napi]
pub fn native_function_check_have_min_maintainability_index(
  items_json: String,
  min: u32,
  is_not: bool,
) -> napi::Result<NapiRuleResult> {
  with_located_functions(&items_json, |located| {
    Ok(rules::functions::check_have_min_maintainability_index(
      located, min, is_not,
    ))
  })
}

#[napi]
pub fn native_function_check_have_name_matching_file_name(
  items_json: String,
  is_not: bool,
) -> napi::Result<NapiRuleResult> {
  with_located_functions(&items_json, |located| {
    Ok(rules::functions::check_have_name_matching_file_name(
      located, is_not,
    ))
  })
}

#[napi]
pub fn native_property_check_be_readonly(
  items_json: String,
  is_not: bool,
) -> napi::Result<NapiRuleResult> {
  let dtos: Vec<LocatedPropertyDto> =
    serde_json::from_str(&items_json).map_err(|e| to_napi_err(e.to_string()))?;
  let pairs: Vec<(String, FieldDecl)> = dtos
    .iter()
    .map(|d| (d.file_path.clone(), prop_dto_to_decl(&d.data)))
    .collect();
  let located: Vec<LocatedField<'_>> = pairs
    .iter()
    .map(|(path, decl)| LocatedField {
      file_path: path.as_str(),
      decl,
    })
    .collect();
  Ok(rules::properties::check_be_readonly(&located, is_not).into())
}

#[napi]
pub fn native_check_layered_architecture_on_files(
  files_json: String,
  spec_json: String,
) -> napi::Result<NapiRuleResult> {
  let ir = parse_files_json_to_ir(&files_json)?;
  let spec: LayeredArchitectureSpec =
    serde_json::from_str(&spec_json).map_err(|e| to_napi_err(e.to_string()))?;
  rules::layers::check_layered_architecture(&ir.files, &spec)
    .map(Into::into)
    .map_err(to_napi_err)
}
