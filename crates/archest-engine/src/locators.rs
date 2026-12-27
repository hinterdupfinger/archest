//! Language-independent AST & dependency graph locators for Archest.

use std::collections::{BTreeMap, BTreeSet};

use archest_ir::{
  CallableDecl, FieldDecl, FileNode, FileQuery, FunctionQuery, ProjectIr, PropertyQuery, TypeDecl,
  TypeKind, TypeQuery,
};

use crate::paths::{compile_slice_pattern, is_file_in_folder};
use crate::pattern::PatternMatcher;

#[derive(Debug, Clone, Copy)]
pub struct LocatedType<'a> {
  pub file_path: &'a str,
  pub decl: &'a TypeDecl,
}

#[derive(Debug, Clone, Copy)]
pub struct LocatedCallable<'a> {
  pub file_path: &'a str,
  pub decl: &'a CallableDecl,
}

#[derive(Debug, Clone, Copy)]
pub struct LocatedField<'a> {
  pub file_path: &'a str,
  pub decl: &'a FieldDecl,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct ItemIndexRef {
  pub file_idx: u32,
  pub item_idx: u32,
  pub dto_idx: u32,
}

#[derive(Debug)]
pub struct LocatedSlices<'a> {
  pub matcher: PatternMatcher,
  pub slice_ids: BTreeSet<String>,
  pub slice_files: BTreeMap<String, Vec<&'a FileNode>>,
}

pub fn locate_type_refs(
  project: &ProjectIr,
  query: &TypeQuery,
) -> Result<Vec<ItemIndexRef>, String> {
  let mut items: Vec<(ItemIndexRef, LocatedType<'_>)> = Vec::new();

  for (file_idx, file) in project.files.iter().enumerate() {
    let mut class_dto_idx = 0u32;
    for (item_idx, decl) in file.types.iter().enumerate() {
      let dto_idx = if query.classes_only {
        if !decl.is_class_like {
          continue;
        }
        let current = class_dto_idx;
        class_dto_idx += 1;
        current
      } else {
        item_idx as u32
      };

      items.push((
        ItemIndexRef {
          file_idx: file_idx as u32,
          item_idx: item_idx as u32,
          dto_idx,
        },
        LocatedType {
          file_path: file.path.as_str(),
          decl,
        },
      ));
    }
  }

  filter_indexed_type_items(&mut items, project.project_root.as_deref(), query)?;
  Ok(items.into_iter().map(|(idx_ref, _)| idx_ref).collect())
}

pub fn locate_types<'a>(
  project: &'a ProjectIr,
  query: &TypeQuery,
) -> Result<Vec<LocatedType<'a>>, String> {
  let refs = locate_type_refs(project, query)?;
  Ok(
    refs
      .into_iter()
      .map(|r| {
        let file = &project.files[r.file_idx as usize];
        LocatedType {
          file_path: file.path.as_str(),
          decl: &file.types[r.item_idx as usize],
        }
      })
      .collect(),
  )
}

fn filter_type_items<'a>(
  items: &mut Vec<LocatedType<'a>>,
  project_root: Option<&str>,
  query: &TypeQuery,
) -> Result<(), String> {
  let mut wrapped: Vec<((), LocatedType<'a>)> = items.drain(..).map(|item| ((), item)).collect();
  filter_indexed_type_items(&mut wrapped, project_root, query)?;
  items.extend(wrapped.into_iter().map(|(_, item)| item));
  Ok(())
}

fn filter_indexed_type_items<'a, T>(
  items: &mut Vec<(T, LocatedType<'a>)>,
  project_root: Option<&str>,
  query: &TypeQuery,
) -> Result<(), String> {
  if let Some(ref kind_str) = query.kind {
    let expected = TypeKind::parse(kind_str)
      .ok_or_else(|| format!("Type kind '{kind_str}' is not supported."))?;
    items.retain(|(_, item)| item.decl.kind == expected);
  }

  if let Some(ref folder) = query.in_folder {
    let effective_root = project_root.filter(|r| !r.is_empty());
    items.retain(|(_, item)| is_file_in_folder(item.file_path, effective_root, folder));
  }

  if let Some(ref pattern) = query.match_name_pattern {
    let matcher = PatternMatcher::new(pattern)?;
    items.retain(|(_, item)| {
      item
        .decl
        .name
        .as_deref()
        .is_some_and(|name| matcher.is_match(name))
    });
  }

  if let Some(ref decorator) = query.with_decorator {
    items.retain(|(_, item)| item.decl.has_annotation(decorator));
  }

  if let Some(ref base) = query.extending {
    items.retain(|(_, item)| item.decl.extends.iter().any(|ext| ext == base));
  }

  if let Some(ref iface) = query.implementing {
    items.retain(|(_, item)| item.decl.implements.iter().any(|imp| imp == iface));
  }

  if let Some(ref modifier) = query.having_modifier {
    let mut err_opt: Option<String> = None;
    items.retain(|(_, item)| match item.decl.has_modifier_name(modifier) {
      Ok(val) => val,
      Err(err) => {
        err_opt = Some(err);
        false
      }
    });
    if let Some(err) = err_opt {
      return Err(err);
    }
  }

  Ok(())
}

pub fn locate_function_refs(
  project: &ProjectIr,
  query: &FunctionQuery,
) -> Result<Vec<ItemIndexRef>, String> {
  let mut items: Vec<(ItemIndexRef, LocatedCallable<'_>)> = project
    .files
    .iter()
    .enumerate()
    .flat_map(|(file_idx, file)| {
      file
        .callables
        .iter()
        .enumerate()
        .map(move |(item_idx, decl)| {
          (
            ItemIndexRef {
              file_idx: file_idx as u32,
              item_idx: item_idx as u32,
              dto_idx: item_idx as u32,
            },
            LocatedCallable {
              file_path: file.path.as_str(),
              decl,
            },
          )
        })
    })
    .collect();

  filter_indexed_function_items(&mut items, project.project_root.as_deref(), query)?;
  Ok(items.into_iter().map(|(idx_ref, _)| idx_ref).collect())
}

pub fn locate_functions<'a>(
  project: &'a ProjectIr,
  query: &FunctionQuery,
) -> Result<Vec<LocatedCallable<'a>>, String> {
  let refs = locate_function_refs(project, query)?;
  Ok(
    refs
      .into_iter()
      .map(|r| {
        let file = &project.files[r.file_idx as usize];
        LocatedCallable {
          file_path: file.path.as_str(),
          decl: &file.callables[r.item_idx as usize],
        }
      })
      .collect(),
  )
}

fn filter_function_items<'a>(
  items: &mut Vec<LocatedCallable<'a>>,
  project_root: Option<&str>,
  query: &FunctionQuery,
) -> Result<(), String> {
  let mut wrapped: Vec<((), LocatedCallable<'a>)> =
    items.drain(..).map(|item| ((), item)).collect();
  filter_indexed_function_items(&mut wrapped, project_root, query)?;
  items.extend(wrapped.into_iter().map(|(_, item)| item));
  Ok(())
}

fn filter_indexed_function_items<'a, T>(
  items: &mut Vec<(T, LocatedCallable<'a>)>,
  project_root: Option<&str>,
  query: &FunctionQuery,
) -> Result<(), String> {
  if let Some(ref folder) = query.in_folder {
    let effective_root = project_root.filter(|r| !r.is_empty());
    items.retain(|(_, item)| is_file_in_folder(item.file_path, effective_root, folder));
  }

  if let Some(ref pattern) = query.match_name_pattern {
    let matcher = PatternMatcher::new(pattern)?;
    items.retain(|(_, item)| {
      item
        .decl
        .name
        .as_deref()
        .is_some_and(|name| matcher.is_match(name))
    });
  }

  if let Some(is_top_level) = query.is_top_level {
    items.retain(|(_, item)| item.decl.is_top_level == is_top_level);
  }

  Ok(())
}

pub fn locate_property_refs(
  project: &ProjectIr,
  query: &PropertyQuery,
) -> Result<Vec<ItemIndexRef>, String> {
  let mut items: Vec<(ItemIndexRef, LocatedField<'_>)> = project
    .files
    .iter()
    .enumerate()
    .flat_map(|(file_idx, file)| {
      file.fields.iter().enumerate().map(move |(item_idx, decl)| {
        (
          ItemIndexRef {
            file_idx: file_idx as u32,
            item_idx: item_idx as u32,
            dto_idx: item_idx as u32,
          },
          LocatedField {
            file_path: file.path.as_str(),
            decl,
          },
        )
      })
    })
    .collect();

  if let Some(ref folder) = query.in_folder {
    let effective_root = project.project_root.as_deref().filter(|r| !r.is_empty());
    items.retain(|(_, item)| is_file_in_folder(item.file_path, effective_root, folder));
  }

  if let Some(ref pattern) = query.match_name_pattern {
    let matcher = PatternMatcher::new(pattern)?;
    items.retain(|(_, item)| matcher.is_match(&item.decl.name));
  }

  Ok(items.into_iter().map(|(idx_ref, _)| idx_ref).collect())
}

pub fn locate_properties<'a>(
  project: &'a ProjectIr,
  query: &PropertyQuery,
) -> Result<Vec<LocatedField<'a>>, String> {
  let refs = locate_property_refs(project, query)?;
  Ok(
    refs
      .into_iter()
      .map(|r| {
        let file = &project.files[r.file_idx as usize];
        LocatedField {
          file_path: file.path.as_str(),
          decl: &file.fields[r.item_idx as usize],
        }
      })
      .collect(),
  )
}

pub fn locate_file_indices(
  project: &ProjectIr,
  query: &FileQuery,
) -> Result<Vec<u32>, String> {
  let mut files: Vec<(u32, &FileNode)> = project
    .files
    .iter()
    .enumerate()
    .map(|(idx, f)| (idx as u32, f))
    .collect();

  if let Some(ref folder) = query.in_folder {
    let effective_root = project.project_root.as_deref().filter(|r| !r.is_empty());
    files.retain(|(_, file)| is_file_in_folder(&file.path, effective_root, folder));
  }

  if let Some(ref pattern) = query.match_name_pattern {
    let matcher = PatternMatcher::new(pattern)?;
    files.retain(|(_, file)| matcher.is_match(&file.path));
  }

  if let Some(ref fn_query) = query.with_function {
    let mut filtered = Vec::with_capacity(files.len());
    for (idx, file) in files {
      let mut file_fns: Vec<LocatedCallable<'_>> = file
        .callables
        .iter()
        .map(|decl| LocatedCallable {
          file_path: file.path.as_str(),
          decl,
        })
        .collect();
      filter_function_items(&mut file_fns, project.project_root.as_deref(), fn_query)?;
      if !file_fns.is_empty() {
        filtered.push((idx, file));
      }
    }
    files = filtered;
  }

  if let Some(ref cl_query) = query.with_class {
    let mut class_q = cl_query.clone();
    class_q.classes_only = true;
    let mut filtered = Vec::with_capacity(files.len());
    for (idx, file) in files {
      let mut file_classes: Vec<LocatedType<'_>> = file
        .types
        .iter()
        .filter(|t| t.is_class_like)
        .map(|decl| LocatedType {
          file_path: file.path.as_str(),
          decl,
        })
        .collect();
      filter_type_items(&mut file_classes, project.project_root.as_deref(), &class_q)?;
      if !file_classes.is_empty() {
        filtered.push((idx, file));
      }
    }
    files = filtered;
  }

  if let Some(ref ty_query) = query.with_type {
    let mut filtered = Vec::with_capacity(files.len());
    for (idx, file) in files {
      let mut file_types: Vec<LocatedType<'_>> = file
        .types
        .iter()
        .map(|decl| LocatedType {
          file_path: file.path.as_str(),
          decl,
        })
        .collect();
      filter_type_items(&mut file_types, project.project_root.as_deref(), ty_query)?;
      if !file_types.is_empty() {
        filtered.push((idx, file));
      }
    }
    files = filtered;
  }

  Ok(files.into_iter().map(|(idx, _)| idx).collect())
}

pub fn locate_files<'a>(
  project: &'a ProjectIr,
  query: &FileQuery,
) -> Result<Vec<&'a FileNode>, String> {
  let indices = locate_file_indices(project, query)?;
  Ok(
    indices
      .into_iter()
      .map(|idx| &project.files[idx as usize])
      .collect(),
  )
}

pub fn locate_slices<'a>(
  project: &'a ProjectIr,
  pattern: &str,
) -> Result<LocatedSlices<'a>, String> {
  let matcher = compile_slice_pattern(pattern)?;
  let mut slice_ids = BTreeSet::new();
  let mut slice_files: BTreeMap<String, Vec<&'a FileNode>> = BTreeMap::new();

  for file in &project.files {
    if let Some(slice_id) = matcher.capture_first(&file.path) {
      let id_owned = slice_id.to_string();
      slice_ids.insert(id_owned.clone());
      slice_files.entry(id_owned).or_default().push(file);
    }
  }

  Ok(LocatedSlices {
    matcher,
    slice_ids,
    slice_files,
  })
}
