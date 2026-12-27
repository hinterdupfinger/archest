# Version Management & Release Flow

Guidelines on repository version tracking, package dependencies, and CI/CD publishing.

## Version Tracking

- **Source of Truth**: The root-level [`package.json`](file:///Users/jonathan/projects/vitest-arch/package.json) is the primary source of truth for version numbers.
- **Rust Workspace Crates**: Centralized in `[workspace.package]` inside the root [`Cargo.toml`](file:///Users/jonathan/projects/vitest-arch/Cargo.toml); all crates under `crates/` inherit `version.workspace = true`.
- **Gradle Projects**: Subproject version numbers are resolved dynamically at build time by reading the root `package.json` version and appending `-SNAPSHOT` for development builds (or using the release tag value when deployed in CI). Do not hardcode versions inside JVM subproject build scripts.

---

## CI/CD Integration

The CI workflow in `.github/workflows/ci.yml` builds per-ecosystem native binaries (`@archest/core-rust` NAPI `.node` addons with `lang-ts` and `archest-uniffi` dynamic libraries with `lang-jvm`) for macOS, Windows, and Linux in a matrix job, bundles them into multi-platform NPM packages and JVM JARs, and publishes upon release tag triggers (`v*`). Do not modify coordinates (`org.archest`) or the repository endpoint unless instructed.
