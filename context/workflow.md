# Developer Workflow & Code Quality

Guidelines for code quality, linting, testing, and standard development rules in the Archest repository.

## Mandatory Agent Workflow

Before concluding any task or reporting success to the user, you **MUST** ensure both code quality and test integrity by running the following commands:

1. **Rust Linting & Conformance Tests**:

   ```bash
   cargo clippy --workspace --all-targets --all-features -- -D warnings
   cargo test --workspace --all-features
   ```

   _Verifies `archest-ir`, `archest-frontend-api`, all `archest-lang-*` frontends, `archest-engine` conformance tests, `archest-napi`, and `archest-uniffi`._

2. **Linting & Formatting (TS/JS/JSON)**:

   ```bash
   pnpm check
   ```

   _Runs Biome across the workspace. All files must pass linting and formatting without warnings._

3. **Building & Testing (TS/JS/Node & Docs)**:

   ```bash
   pnpm build && pnpm -r test
   ```

   _Compiles `@archest/core-rust` (`archest-napi`), `@archest/core`, `@archest/vitest`, `@archest/jest`, and `docs`, then runs all unit, dogfooding, and `examples/*` test suites._

4. **Building & Testing (JVM)**:

   ```bash
   cargo build --release -p archest-uniffi --lib --bin uniffi-bindgen --no-default-features --features lang-jvm
   cd jvm && ./gradlew test
   ```

   _Generates UniFFI Kotlin bindings into `build/generated/source/uniffi/main/kotlin`, packages native libraries, and executes the JUnit 6 and Kotest suites under JDK 26._

---

## Linting Rules & Biome

- **Strict Biome Compliance**: We use `biome` for all JS/TS/JSON linting and formatting.
- **DO NOT** disable global rules in `biome.json`.
- If you must use `any` or non-null assertions (`!`), use inline suppression comments with a clear justification:

  ```typescript
  // biome-ignore lint/suspicious/noExplicitAny: Generic matcher dispatch signature
  ```

---

## Development Reminders

- **Single Source of Truth in Rust**: Implement new locators, regex filters, and rule logic in `crates/archest-engine` rather than duplicating logic across TypeScript and Java.
- **Node Built-ins**: When modifying `vite.config.ts`, keep Node built-ins (`node:path`, `node:fs`) and `@archest/core-rust` externalized appropriately.
- **Regex Matchers**: Pattern options (`matchNamePattern`, `toDependOnExternalModule`) accept both `RegExp` and `string` in JS/TS and `Pattern` or `String` on the JVM, delegated to `archest-engine::pattern::PatternMatcher`.
