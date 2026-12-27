# Archest Public API Migration Codemod

Automated [Codemod](https://github.com/codemod/codemod) (`engine: "2.2"`, powered by `codemod/ast-grep`) that upgrades TypeScript, JavaScript, Java, and Kotlin test suites to the latest Archest public API.

## What It Migrates

### TypeScript & JavaScript (`@archest/vitest`, `@archest/jest`, `@archest/core`, `@archest/core-rust`)

- `FileQueryOptions.hasClass` → `FileQueryOptions.withClass` (object literals, shorthand properties, type signatures, and member accesses)
- `FileQueryOptions.hasFunction` → `FileQueryOptions.withFunction`
- `checkDependOnFilesInFolder` → `fileCheckDependOnFilesInFolder`
- `checkDependOnExternalModule` → `fileCheckDependOnExternalModule`
- `archestProject.getProjectData()` → `archestProject.projectData()` (when `@archest/core-rust` is imported)
- `parseProjectRust(files)` → `ArchestProject.parse(files).projectData()`
- Legacy doc snippet `.shouldNotAccessAnyLayer()` → `.shouldNotBeAccessedByAnyLayer()`

### Java & Kotlin (`org.archest.core`, `org.archest.junit6`, `org.archest.kotest`)

- `FileQueryOptions.hasClass(...)` / `getHasClass()` → `withClass(...)` / `getWithClass()`
- `FileQueryOptions.hasFunction(...)` / `getHasFunction()` → `withFunction(...)` / `getWithFunction()`
- `RuleChecks.checkDependOnFilesInFolder(...)` → `RuleChecks.fileCheckDependOnFilesInFolder(...)`
- `RuleChecks.checkDependOnExternalModule(...)` → `RuleChecks.fileCheckDependOnExternalModule(...)`
- `.shouldNotAccessAnyLayer()` → `.shouldNotBeAccessedByAnyLayer()`

> Files that do not reference `@archest/` or `org.archest` are skipped automatically in the native Rust engine so unrelated helpers (such as DOM `.hasClass(...)` utilities) are never modified.

## Usage

Run directly against any target project or monorepo using the Codemod CLI:

```bash
npx codemod@latest workflow run \
  -w ./codemods/archest-public-api-migration/src/workflow.ts \
  --target /path/to/your-project
```

## Development & Testing

```bash
cd codemods/archest-public-api-migration
pnpm run validate
pnpm test
```
