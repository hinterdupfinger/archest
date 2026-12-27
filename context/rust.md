# Rust Engine, Language Frontends & FFI Bindings

Archest delegates AST parsing, workspace file discovery, locator filtering, graph/cycle analysis, layered architecture verification, and all architectural rule evaluation to a language-independent Rust workspace under `crates/`.

## Workspace Crate Topology

- **`crates/archest-ir`**: Pure language-independent Intermediate Representation (`ProjectIr`, `FileNode`, `TypeDecl`, `TypeKind`, `CallableDecl`, `FieldDecl`, `Visibility`, `Modifier`), query specifications (`FileQuery`, `TypeQuery`, `FunctionQuery`, `PropertyQuery`), and backward-compatible DTO projections (`ProjectData`).
- **`crates/archest-frontend-api`**: Defines the two-phase `LanguageFrontend` plugin trait (`parse_source` and `resolve_dependencies`) plus shared Tree-Sitter McCabe Cyclomatic Complexity and Halstead Maintainability Index helpers.
- **`crates/frontends/archest-lang-ts`**: TypeScript/JavaScript/JSX/TSX + Vue/Svelte `<script>` extraction, native JSONC `tsconfig.json` reader (`extends`, `files`, `include`, `exclude` globbing), and relative/`paths`/`baseUrl` import resolution.
- **`crates/frontends/archest-lang-jvm`**: Java & Kotlin Tree-Sitter AST extraction (`class`, `interface`, `enum`, `record`, Kotlin `object`) and package/wildcard/same-package dependency resolution.
- **`crates/archest-engine`**: Language-agnostic `FrontendRegistry`, directory scanner (`ignore` + `globset`), lookahead-capable `PatternMatcher`, all 6 locators, and all 17+ rule evaluators. Feature-gated per ecosystem (`lang-ts`, `lang-jvm`, etc.).
- **`crates/bindings/archest-napi`**: `napi-rs` binding compiled with `features = ["lang-ts"]` into `packages/core-rust` (`@archest/core-rust`).
- **`crates/bindings/archest-uniffi`**: Multi-language `UniFFI` binding compiled per ecosystem (e.g., `--no-default-features --features lang-jvm` for JVM). Can generate bindings for Kotlin, Python, Swift, and Ruby.

## Core Concepts

- **NAPI Bindings**: Run `pnpm --filter @archest/core-rust build` to compile `crates/bindings/archest-napi` and regenerate `packages/core-rust/index.js` and `index.d.ts`.
- **Native State Isolation**: `ArchestProject` instances attached to JS locators are defined as non-enumerable properties so Vitest's `expect()` deep-cloner does not strip native C++ handles.
- **Testing Without `tsrs`**: Unit tests in TypeScript use `ArchestProject.fromSources(...)` via `testUtils.ts` (`createSourceFile`, `createMockProgram`) for zero-disk-I/O parsing directly in the Rust engine.

## Adding a New Language Ecosystem

1. **Create a Frontend Crate**: Add `crates/frontends/archest-lang-<lang>` implementing `archest_frontend_api::LanguageFrontend` (`parse_source` -> `ParsedFile` and `resolve_dependencies`).
2. **Register Feature Flag**: Add `lang-<lang> = ["dep:archest-lang-<lang>"]` to `crates/archest-engine/Cargo.toml` and register the frontend in `FrontendRegistry::default()`.
3. **Generate or Wire FFI**: Build `archest-uniffi` with `--no-default-features --features lang-<lang>` and run `uniffi-bindgen generate --language <python|kotlin|swift|ruby>` (or expose native Rust APIs directly for `cargo test`).
4. **Thin Host Test Adapter**: Wrap the generated FFI client in an idiomatic ~250 LOC test-runner DSL (`pytest`, `go test`, `xUnit`, etc.) — all locators and rules execute automatically in `archest-engine`.
