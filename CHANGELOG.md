# Changelog

All notable changes to **Archest** are documented in this file.

The format is based on [Keep a Changelog](https://keepachangelog.com/en/1.1.0/), and this project adheres to [Semantic Versioning](https://semver.org/spec/v2.0.0.html).

---

## [Unreleased]

---

## [2.0.0] - 2026-12-27

### Breaking Changes (Public API)

- **`FileQueryOptions` filter keys (`Node` & `JVM`)**:
  - Renamed `hasClass` to `withClass` (and Java getter `getHasClass()` to `getWithClass()`) to align with prepositional query naming (`withDecorator`).
  - Renamed `hasFunction` to `withFunction` (and Java getter `getHasFunction()` to `getWithFunction()`).
- **Unified `fileCheck*` rule functions (`@archest/core` & JVM `RuleChecks`)**:
  - Renamed `checkDependOnFilesInFolder` to `fileCheckDependOnFilesInFolder`.
  - Renamed `checkDependOnExternalModule` to `fileCheckDependOnExternalModule`.
  - _(High-level Vitest, Jest, JUnit 6, and Kotest matchers such as `.toDependOnFilesInFolder(...)` and `shouldDependOnFilesInFolder` remain unchanged.)_
- **Native FFI bindings (`@archest/core-rust` & `archest-uniffi`)**:
  - Flattened the Rust workspace to top-level `crates/` (`archest-ir`, `archest-frontend-api`, `archest-lang-ts`, `archest-lang-jvm`, `archest-engine`, `archest-napi`, and `archest-uniffi`, replacing the nested `packages/core-rust/crates/archest-jvm` crate).
  - Renamed `ArchestProject.getProjectData()` to `ArchestProject.projectData()` in `@archest/core-rust` (and exposed typed UniFFI records via `ArchestProject.projectData()` on `archest-uniffi`).
  - Removed deprecated `parseProjectRust()` NAPI export in favor of `ArchestProject.parseTsConfig(...)` / `ArchestProject.parse(files)`.
  - `ArchestProject.parseMock(json)` now throws a descriptive NAPI error on malformed JSON instead of silently returning an empty project.

#### Automated Migration ([Codemod](https://github.com/codemod/codemod))

Upgrade existing TypeScript, JavaScript, Java, and Kotlin test suites in one command using the bundled Codemod 2.2 workflow in [codemods/archest-public-api-migration](codemods/archest-public-api-migration/README.md):

```bash
npx codemod@latest workflow run \
  -w ./codemods/archest-public-api-migration/src/workflow.ts \
  --target /path/to/your-project
```

### Added

- **Language-Independent Rust Engine (`crates/archest-engine`) & Pluggable Frontends**:
  - Consolidated all 6 locators, lookahead-capable regex matching, deterministic slice & file cycle detection, layered architecture verification, and all 17 architectural rule evaluators into Rust (`archest-engine`), eliminating `N × M` rule duplication and semantic drift across TypeScript and Java.
  - Added two-phase `LanguageFrontend` plugin trait (`archest-frontend-api`) with dedicated `archest-lang-ts` and `archest-lang-jvm` crates.
  - Added language-independent `project.getTypes(options)` (`TypeLocator` / `TypeQueryOptions`) supporting `class`, `interface`, `enum`, `record`, `object`, `struct`, `trait`, and `typeAlias` across Vitest, Jest, JUnit 6, and Kotest.
- **Native Rust `tsconfig.json` & Workspace Discovery (Zero Runtime `tsrs` or `Jackson`)**:
  - Implemented native JSONC `tsconfig.json` parsing (`extends` chains, `files`/`include`/`exclude` globbing, `.vue`/`.svelte` discovery, and `compilerOptions.paths`/`baseUrl` alias resolution) in `archest-lang-ts` and in-memory `ArchestProject.fromSources(...)` parsing, removing `tsrs` from runtime `dependencies` of `@archest/core`, `@archest/vitest`, and `@archest/jest` (`tsrs` remains a build-time devDependency for `.d.ts` emission).
  - Replaced JSON AST serialization on the JVM with typed `UniFFI` records and `ArchestProject.scanDirectory(...)`, removing `jackson-databind` and `jackson-module-kotlin` from `org.archest:archest-core-java`.
- **String Shorthand for `parseProject`**: `parseProject('./tsconfig.json')` is now officially typed alongside `parseProject({ tsConfigFilePath: './tsconfig.json' })`.
- **Shared Matcher Factory**: Exported `createMatchers()` and `ArchestMatchers` from `@archest/core`, deduplicating matcher implementations across `@archest/vitest` and `@archest/jest`.
- **JVM ARM64 Support**: Added `linux-aarch64` and `win32-aarch64` native library resolution (with fallback) in `org.archest.core.NativeLoader`.
- **Renovate Bot Configuration**: Added `renovate.json` covering npm/pnpm, Cargo, Gradle, and GitHub Actions while preserving wildcard `peerDependencies`.
- **Documentation Vector Assets & 3-Tier Design Tokens**: Added custom SVG icons (`favicon.svg`, `icon-rust-engine.svg`, `icon-matchers.svg`, `icon-cycles.svg`), metric-matched `@font-face` CLS fallbacks, 3-tier CSS custom properties (`--prim-*`, `--sem-*`, `--comp-*`), `@media (hover: hover)` gating, `:focus-visible` outlines, and `@media (prefers-reduced-motion: reduce)` support.

### Changed

- **Version-Agnostic Vitest & Jest Peer Dependencies**:
  - Relaxed `peerDependencies` in `@archest/vitest` to `"vitest": "*"` and in `@archest/jest` to `"jest": "*"`.
  - Removed the `typescript` peer dependency from `@archest/core`, `@archest/vitest`, and `@archest/jest`.
  - Augmented `Chai.Assertion` alongside `AsymmetricMatchersContaining` in `@archest/vitest` so future Vitest major releases no longer cause `TS2428` generic type-parameter mismatches or require new `@archest/vitest` releases.
- **Upgraded Toolchain & Ecosystem Dependencies**:
  - Upgraded Rust crates to `napi 3.18` (`@napi-rs/cli 3.13`), `uniffi 0.33`, `tree-sitter 0.27`, `tree-sitter-kotlin-ng 1.1` (fixing Kotlin class, interface, object, property, and function identifier extraction), and `thiserror 2.0`.
  - Upgraded JVM toolchain to Gradle `9.9.4`, Kotlin `2.5.0`, JUnit Jupiter `6.1.3`, Kotest `6.3.0`, and JSpecify `1.0.1`.
  - Upgraded JS/TS workspace devDependencies to Biome `2.6.12`, Turbo `2.11.17`, Vite `8.4.6`, Vitest `5.1.2`, and Jest `30.5.2`.
- **Idiomatic Rust Refactoring**: Decomposed AST walkers into per-language frontends, eliminated full-file string clones via `Cow<'_, str>`, normalized 0–100 SEI/Visual Studio Maintainability Index scaling (`/ 171.0`), and cleared all Clippy warnings under `-D warnings`.

### Fixed

- **TypeScript/JavaScript Relative Dependency & Cycle Resolution**: Lexically resolved relative TS/JS imports (`./...`, `../...`) against known project files in `archest-core` so `toBeFreeOfCycles()`, slice checks, and layer checks accurately match cross-folder file dependencies, with deterministic `BTreeMap` cycle ordering.
- **Cross-Platform JVM Folder Matching**: Normalized Windows (`\`) and POSIX (`/`) path separators in JVM `inFolder` and `fileCheckDependOnFilesInFolder` checks.
- **macOS Mach-O Linker Alignment**: Disabled post-link release debuginfo stripping (`strip = "none"`) in `packages/core-rust/Cargo.toml` to prevent `dyld` `mis-aligned LINKEDIT string pool` errors on modern macOS toolchains.

---

## [1.0.6] - 2026-09-03

### Changed

- Upgraded workspace dependencies and test suites to **Vitest 5.0** and **Vite 8.2**.
- Added explicit `vitest` and `jest` `peerDependencies` entries to `@archest/vitest` and `@archest/jest`.
- Enhanced architectural test examples (`basic-usage`, `nestjs-usage`, `nextjs-usage`, `vue-usage`, `jest-usage`) and agent skills with non-empty locator counter-checks.

---

## [1.0.5] - 2026-07-30

### Changed

- Added initial TypeScript v7 peer dependency range compatibility across `@archest/core`, `@archest/vitest`, and `@archest/jest`.

---

## [1.0.4] - 2026-05-27

### Added

- **JVM Ecosystem Support (`Java` & `Kotlin`)**:
  - Added `tree-sitter-java` and `tree-sitter-kotlin` AST parsing and package/wildcard import resolution to `archest-core`.
  - Added `archest-jvm` UniFFI bindings crate and `org.archest:archest-core-java` multi-platform JAR packaging.
  - Added `org.archest:archest-junit6` Jupiter extension (`@AnalyzeClasses`, `@ArchTest`, `ArchestRules`, `ArchestAssertions`).
  - Added `org.archest:archest-kotest` idiomatic Kotlin infix/extension matchers DSL.
  - Added multi-OS CI/CD matrix publishing to GitHub Packages Maven Registry.

---

## [1.0.3] - 2026-05-22

### Fixed

- Updated Vitest and `@vitest/expect` TypeScript module augmentations for custom matchers.
- Restored `toDependOnExternalModule` API reference documentation.

---

## [1.0.2] - 2026-05-22

### Fixed

- Fixed empty test suite exit code in `@archest/jest` (`--passWithNoTests`).
- Resolved Biome lint and formatting warnings across all packages.

---

## [1.0.1] - 2026-05-21

### Added

- Initial release of the **Archest** monorepo:
  - High-performance native Rust AST & graph engine (`@archest/core-rust`) powered by `napi-rs` and `tree-sitter` (with `.vue` and `.svelte` `<script>` extraction).
  - Functional core rule & locator library (`@archest/core`) supporting files, classes, functions, properties, domain slices, layered architectures, cyclomatic complexity, maintainability index, and Robert C. Martin's Distance from the Main Sequence.
  - Official test runner packages `@archest/vitest` and `@archest/jest`.
  - Example workspaces (`basic-usage`, `nestjs-usage`, `nextjs-usage`, `vue-usage`, `jest-usage`), Docusaurus documentation site, and official Archest Agent Skill.
