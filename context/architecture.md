# Codebase Architecture & Testing

Guidelines on functional architecture patterns, project structure constraints, and testing strategies.

## Codebase Architecture & Design Principles

- **Thick Rust Engine, Thin Functional Host SDKs**:
  - Language-agnostic IR, workspace scanning, locators, cycle/slice solvers, layered architecture verification, and all rule checks live in Rust (`crates/archest-ir`, `crates/archest-frontend-api`, `crates/frontends/archest-lang-*`, `crates/archest-engine`).
  - Host SDKs (`packages/core`, `jvm/archest-core-java`) are thin functional DTO/builder layers delegating query filtering and rule evaluation to native bindings (`archest-napi` and `archest-uniffi`). In `@archest/core`, `parseProject()` locators carry zero-copy Rust IR index handles (`_fileIndices`, `_itemRefs`) with lazy DTO materialization so rule assertions never serialize AST JSON unless `.files` / `.projectData` is explicitly read.
- **Functional & Modular (TS)**: Avoid ES6 classes in TypeScript packages unless required by error boundaries. Use DTOs and pure functions.
- **Internal Architecture Enforcement**:
  - Enforced by `packages/vitest/test/architecture.test.ts`.
  - **File Naming Constraint**: Top-level functions in `@archest/core` must match their filename (e.g., `locateTypes` lives in `src/declarations/locateTypes.ts`), and implementation files export at most 1 function.

---

## Testing Strategy

- **Engine Conformance Tests**: Multi-language locator and rule parity tests live in `crates/archest-engine/tests/conformance.rs` and run via `cargo test --workspace --all-features`.
- **Colocation (TS)**: Unit tests for `@archest/core` wrappers are colocated next to their implementation (e.g., `locateTypes.test.ts` next to `locateTypes.ts`).
- **Test Isolation**: `testUtils.ts` provides `createSourceFile` and `createMockProgram` backed by in-memory `ArchestProject.fromSources(...)` (no disk I/O and no runtime `tsrs` dependency).
- **Test Exclusions**: `packages/core/tsconfig.json` excludes `src/**/*.test.ts` and `src/testUtils.ts`.
