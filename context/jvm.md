# JVM Integration (Java & Kotlin)

The framework exports typed native bindings via `crates/bindings/archest-uniffi` to Gradle subprojects located in `jvm/` targeting **JUnit 6** and **Kotest**.

## Core Guidelines

- **JDK 26 & Foojay Toolchains**: Compilation and execution run on **JDK 26** resolved automatically via `org.gradle.toolchains.foojay-resolver-convention` (version `1.0.0`).
- **Bytecode Target Constraints**: Bytecode output targets must remain compatible with **Java 17** (`JVM target 17` for both `JavaCompile` and `KotlinCompile`).
- **Zero JSON / Jackson Dependency**: `archest-core-java` communicates with `archest-uniffi` via typed UniFFI records (`FfiProjectData`, `FfiFileQuery`, `FfiTypeQuery`, `FfiRuleResult`) over JNA — do not re-introduce `jackson-databind` or host-side rule re-implementations.
- **JNA Dynamic Library Packaging**:
  - Compiled UniFFI binaries (`libarchest_uniffi.*` / `archest_uniffi.*`) are copied from the root Cargo `target/release/` directory into standard JNA platform resource folders (`darwin-aarch64`, `linux-x86-64`, `win32-x86-64`).
  - All `Jar` tasks must declare explicit dependencies on `copyNativeLib` and `generateUniFFIBindings`.
  - **Generated Source Files**: UniFFI Kotlin bindings (`archest_uniffi.kt`) are generated into `jvm/archest-core-java/build/generated/source/uniffi/main/kotlin/` during Gradle builds so `src/main/` remains strictly clean of generated sources.

## Local Development & Compilation

### 1. Build the Rust UniFFI Binaries Locally

From the repository root:

```bash
cargo build --release -p archest-uniffi --lib --bin uniffi-bindgen --no-default-features --features lang-jvm
```

### 2. Running JVM Tests

```bash
cd jvm && ./gradlew test
```

---

## API Parity

- **Thin Host Delegates**: All new rules, locators, and query options must be implemented once in `crates/archest-engine`, exported via `crates/bindings/archest-napi` and `crates/bindings/archest-uniffi`, and surfaced symmetrically in `@archest/vitest`, `@archest/jest`, `archest-core-java`, `archest-junit6` (`ArchestAssertions`), and `archest-kotest` (`KotestMatchers.kt`).
- **Testing Exclusions**: When asserting dependencies like `notToDependOnFilesInFolder("test")`, scope the file locator query to `src/main/` to avoid test-to-test false positives.
