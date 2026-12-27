//! Language-independent workspace scanner, frontend registry, locator engine, and rule runner.

pub mod locators;
pub mod paths;
pub mod pattern;
pub mod rules;

use std::collections::BTreeSet;
use std::fs;
use std::path::{Path, PathBuf};

use archest_frontend_api::{LanguageFrontend, ParsedFile, ResolveContext};
use archest_ir::{FileNode, ProjectData, ProjectIr, RuleReport, VirtualFile};
use globset::{GlobBuilder, GlobSet, GlobSetBuilder};
use ignore::WalkBuilder;

/// Registry of compiled language frontends active in this engine build.
pub struct FrontendRegistry {
  frontends: Vec<Box<dyn LanguageFrontend>>,
}

impl Default for FrontendRegistry {
  fn default() -> Self {
    let mut frontends: Vec<Box<dyn LanguageFrontend>> = Vec::new();
    #[cfg(feature = "lang-ts")]
    {
      frontends.push(Box::new(archest_lang_ts::TypeScriptFrontend));
    }
    #[cfg(feature = "lang-jvm")]
    {
      frontends.push(Box::new(archest_lang_jvm::JvmFrontend));
    }
    Self { frontends }
  }
}

impl FrontendRegistry {
  pub fn new() -> Self {
    Self::default()
  }

  pub fn with_frontend(mut self, frontend: Box<dyn LanguageFrontend>) -> Self {
    self.frontends.push(frontend);
    self
  }

  pub fn find_for_path(&self, path: &Path) -> Option<&dyn LanguageFrontend> {
    let ext = path.extension()?.to_str()?;
    self
      .frontends
      .iter()
      .find(|fe| fe.supports_extension(ext))
      .map(|fe| fe.as_ref())
  }

  pub fn supported_extensions(&self) -> Vec<&'static str> {
    let mut exts = Vec::new();
    for fe in &self.frontends {
      for &ext in fe.extensions() {
        if !exts.contains(&ext) {
          exts.push(ext);
        }
      }
    }
    exts
  }

  pub fn parse_files_with_context<P: AsRef<Path>>(
    &self,
    files: &[P],
    project_root: Option<String>,
    config_path: Option<&Path>,
  ) -> ProjectIr {
    let mut parsed_files = Vec::with_capacity(files.len());

    for file_ref in files {
      let path = file_ref.as_ref();
      if let Some(frontend) = self.find_for_path(path) {
        if let Ok(source) = fs::read_to_string(path) {
          parsed_files.push(frontend.parse_source(path, &source));
          continue;
        }
      }
      parsed_files.push(ParsedFile {
        node: FileNode {
          path: path.to_string_lossy().to_string(),
          ..Default::default()
        },
        ..Default::default()
      });
    }

    let root_path_buf = project_root.as_ref().map(PathBuf::from);
    let ctx = ResolveContext {
      workspace_root: root_path_buf.as_deref(),
      config_path,
    };
    for fe in &self.frontends {
      fe.resolve_dependencies(&mut parsed_files, &ctx);
    }

    ProjectIr {
      project_root,
      files: parsed_files.into_iter().map(|pf| pf.node).collect(),
    }
  }

  pub fn parse_virtual_sources(
    &self,
    sources: &[VirtualFile],
    project_root: Option<String>,
  ) -> ProjectIr {
    let mut parsed_files = Vec::with_capacity(sources.len());

    for vf in sources {
      let path = Path::new(&vf.path);
      if let Some(frontend) = self.find_for_path(path) {
        parsed_files.push(frontend.parse_source(path, &vf.content));
      } else {
        parsed_files.push(ParsedFile {
          node: FileNode {
            path: vf.path.clone(),
            ..Default::default()
          },
          ..Default::default()
        });
      }
    }

    let root_path_buf = project_root.as_ref().map(PathBuf::from);
    let ctx = ResolveContext {
      workspace_root: root_path_buf.as_deref(),
      config_path: None,
    };
    for fe in &self.frontends {
      fe.resolve_dependencies(&mut parsed_files, &ctx);
    }

    ProjectIr {
      project_root,
      files: parsed_files.into_iter().map(|pf| pf.node).collect(),
    }
  }

  /// Scans a directory for all files supported by registered frontends, ignoring common build/VCS artifacts.
  pub fn scan_directory(
    &self,
    dir: &Path,
    include_globs: Option<&[String]>,
    exclude_globs: Option<&[String]>,
  ) -> Result<Vec<String>, String> {
    let supported = self.supported_extensions();
    let include_set = match include_globs {
      Some(globs) if !globs.is_empty() => Some(compile_globset(globs)?),
      _ => None,
    };
    let exclude_set = match exclude_globs {
      Some(globs) if !globs.is_empty() => Some(compile_globset(globs)?),
      _ => None,
    };

    let walker = WalkBuilder::new(dir)
      .hidden(false)
      .git_ignore(true)
      .filter_entry(|entry| {
        let name = entry.file_name().to_string_lossy();
        !matches!(
          name.as_ref(),
          ".git" | ".turbo" | ".gradle" | ".kotlin" | "node_modules" | "target" | "build" | "dist" | "out"
        )
      })
      .build();

    let mut matched = BTreeSet::new();
    for entry in walker.flatten() {
      if !entry.file_type().is_some_and(|ft| ft.is_file()) {
        continue;
      }
      let path = entry.path();
      let Some(ext) = path.extension().and_then(|e| e.to_str()) else {
        continue;
      };
      let lower_ext = ext.to_ascii_lowercase();
      if !supported.contains(&lower_ext.as_str()) {
        continue;
      }

      let rel_str = path
        .strip_prefix(dir)
        .unwrap_or(path)
        .to_string_lossy()
        .replace('\\', "/");

      if include_set
        .as_ref()
        .is_some_and(|inc| !inc.is_match(&rel_str))
      {
        continue;
      }
      if exclude_set
        .as_ref()
        .is_some_and(|exc| exc.is_match(&rel_str))
      {
        continue;
      }

      matched.insert(path.to_string_lossy().to_string());
    }

    Ok(matched.into_iter().collect())
  }
}

fn compile_globset(patterns: &[String]) -> Result<GlobSet, String> {
  let mut builder = GlobSetBuilder::new();
  for pat in patterns {
    let glob = GlobBuilder::new(pat)
      .literal_separator(true)
      .build()
      .map_err(|err| format!("Invalid glob '{pat}': {err}"))?;
    builder.add(glob);
  }
  builder
    .build()
    .map_err(|err| format!("Failed to compile globset: {err}"))
}

/// High-level stateful project handle used by FFI bindings (NAPI, UniFFI) and native Rust consumers.
#[derive(Debug, Clone)]
pub struct EngineProject {
  pub ir: ProjectIr,
}

impl EngineProject {
  pub fn parse_files<P: AsRef<Path>>(files: &[P]) -> Self {
    let registry = FrontendRegistry::default();
    let ir = registry.parse_files_with_context(files, None, None);
    Self { ir }
  }

  pub fn parse_sources(sources: &[VirtualFile], project_root: Option<String>) -> Self {
    let registry = FrontendRegistry::default();
    let ir = registry.parse_virtual_sources(sources, project_root);
    Self { ir }
  }

  pub fn scan_and_parse(
    dir: &Path,
    include_globs: Option<&[String]>,
    exclude_globs: Option<&[String]>,
  ) -> Result<Self, String> {
    let registry = FrontendRegistry::default();
    let files = registry.scan_directory(dir, include_globs, exclude_globs)?;
    let root = Some(dir.to_string_lossy().to_string());
    let ir = registry.parse_files_with_context(&files, root, None);
    Ok(Self { ir })
  }

  #[cfg(feature = "lang-ts")]
  pub fn parse_tsconfig(
    tsconfig_path: Option<&str>,
    cwd: &Path,
    include_override: Option<&[String]>,
    exclude_override: Option<&[String]>,
  ) -> Result<Self, String> {
    use archest_lang_ts::tsconfig::{discover_tsconfig_files, find_tsconfig};

    let resolved_config = match tsconfig_path {
      Some(explicit) if !explicit.is_empty() => {
        let p = Path::new(explicit);
        let full = if p.is_absolute() {
          p.to_path_buf()
        } else {
          cwd.join(p)
        };
        if !full.is_file() {
          return Err(format!("Could not find tsconfig.json at {}", full.display()));
        }
        full
      }
      _ => find_tsconfig(cwd, "tsconfig.json")
        .ok_or_else(|| "Could not find tsconfig.json".to_string())?,
    };

    let (project_dir, files) =
      discover_tsconfig_files(&resolved_config, include_override, exclude_override)?;

    let registry = FrontendRegistry::default();
    let ir = registry.parse_files_with_context(
      &files,
      Some(project_dir.to_string_lossy().to_string()),
      Some(&resolved_config),
    );
    Ok(Self { ir })
  }

  pub fn from_project_data(data: ProjectData) -> Self {
    Self {
      ir: ProjectIr::from(data),
    }
  }

  pub fn to_project_data(&self) -> ProjectData {
    ProjectData::from(&self.ir)
  }

  pub fn check_file_cycles_for_paths(&self, target_paths: &[String], is_not: bool) -> RuleReport {
    let target_set: std::collections::HashSet<&str> =
      target_paths.iter().map(String::as_str).collect();
    let matched: Vec<&FileNode> = self
      .ir
      .files
      .iter()
      .filter(|f| target_set.contains(f.path.as_str()))
      .collect();
    rules::files::check_be_free_of_cycles(&matched, is_not)
  }
}
