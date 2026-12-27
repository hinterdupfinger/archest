# Agent Instructions (AGENTS.md)

Welcome! If you are an AI agent working on the `archest` repository, you must adhere strictly to the guidelines and workflows documented below.

`archest` is a language-independent architectural testing framework built around a unified native Rust engine (`crates/archest-engine`) with pluggable Tree-Sitter language frontends (`crates/frontends/archest-lang-*`) and thin host test-runner SDKs:

- **Rust Core Workspace (`crates/`)**: `archest-ir` (universal AST & dependency graph IR), `archest-frontend-api` (`LanguageFrontend` plugin trait & McCabe/Halstead metrics), `archest-lang-ts` (TS/JS/Vue/Svelte + native `tsconfig.json` resolution), `archest-lang-jvm` (Java & Kotlin), `archest-engine` (scanner, all locators, cycle/slice/layer solvers, and all architectural rule evaluators), `archest-napi` (`napi-rs` Node addon), and `archest-uniffi` (multi-language `UniFFI` bindings).
- **JavaScript / TypeScript SDKs (`packages/`)**: `@archest/core-rust` (NAPI binary wrapper), `@archest/core` (thin functional TS client), `@archest/vitest`, and `@archest/jest`.
- **JVM SDKs (`jvm/`)**: `archest-core-java` (thin typed UniFFI client over JNA), `archest-junit6`, and `archest-kotest`.

## Project Guidelines & Context Files

To keep instructions modular and token-efficient, review the specific context file corresponding to the area you are modifying:

1. **[Mandatory Workflow & Quality Control](file:///Users/jonathan/projects/vitest-arch/context/workflow.md)**
   - Outlines mandatory validation checks across Cargo (`clippy` & `test`), Biome (`pnpm check`), Node (`pnpm build && pnpm -r test`), and JVM (`./gradlew test`).
2. **[Codebase Architecture & Testing](file:///Users/jonathan/projects/vitest-arch/context/architecture.md)**
   - Details the thick-Rust-engine / thin-host-SDK boundary, functional TS patterns, file naming rules, engine conformance tests, and in-memory unit testing.
3. **[Rust Engine, Language Frontends & FFI Bindings](file:///Users/jonathan/projects/vitest-arch/context/rust.md)**
   - Covers the `crates/` topology, `LanguageFrontend` trait, per-ecosystem feature flags (`lang-ts`, `lang-jvm`), NAPI/UniFFI compilation, and onboarding new languages.
4. **[JVM Integration (Java & Kotlin)](file:///Users/jonathan/projects/vitest-arch/context/jvm.md)**
   - Details JDK 26/Foojay configurations, Java 17 bytecode constraints, typed UniFFI bindings (zero Jackson dependency), JNA packaging, and Gradle task dependencies.
5. **[Version Management & Release Flow](file:///Users/jonathan/projects/vitest-arch/context/releases.md)**
   - Details monorepo version synchronization (`package.json`, root `Cargo.toml` `[workspace.package]`, dynamic Gradle properties) and multi-platform CI/CD publishing.
6. **[User Documentation & Guides](file:///Users/jonathan/projects/vitest-arch/context/docs.md)**
   - Details Docusaurus structures, multi-platform code tab conventions, API parity policies, and local documentation server verification.
