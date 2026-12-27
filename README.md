<img src="./docs/static/img/archest.png" alt="Archest Logo" width="300" />

# Archest

**Enforce strict architectural boundaries directly in Vitest, Jest, JUnit 6, or Kotest — powered by a unified Rust engine.**

Archest is a multi-language architecture testing framework inspired by ArchUnit and Konsist. Every locator, dependency graph solver, slice metric, layered architecture rule, and structural check runs inside a shared native Rust engine (`archest-engine`) with pluggable `tree-sitter` language frontends, exposed as idiomatic matchers and assertions in your existing test runner.

## Features

- ⚡️ **Unified Native Rust Engine**: AST extraction, native `tsconfig.json` & workspace discovery, cycle detection, and all architectural rule checks execute in Rust (`crates/archest-engine`) via per-ecosystem `napi-rs` (Node) and `UniFFI` (JVM) bindings — with zero runtime TypeScript compiler or JSON-mapper bloat.
- 🧪 **Idiomatic Test Runner Integration**: First-class integrations for **Vitest** and **Jest** (JavaScript/TypeScript, Vue, Svelte) as well as **JUnit 6** and **Kotest** (Java & Kotlin).
- 🧬 **Language-Neutral Type & Symbol Model**: Query language-agnostic declarations via `getTypes()` (`class`, `interface`, `enum`, `record`, `object`, `struct`, `trait`, `typeAlias`) or OOP classes via `getClasses()`, alongside `getFiles()`, `getFunctions()`, `getProperties()`, and `getSlices()`.
- 🔄 **Deterministic Cycle Detection**: Traverses resolved internal module and package graphs to catch circular dependencies at both the file and vertical-slice levels.
- 🧱 **Layered Architecture**: Enforce N-Tier, Hexagonal, or Clean Architecture boundaries (`Domain`, `Ports`, `Application`, `Infrastructure`) with a fluent API.
- 📏 **Structural & Coupling Metrics**: Assert maximum McCabe Cyclomatic Complexity, minimum Halstead Maintainability Index, and Robert C. Martin's Distance from the Main Sequence.
- 🔌 **Extensible to New Languages**: Adding a new language ecosystem only requires implementing a two-phase `LanguageFrontend` crate (`crates/frontends/archest-lang-*`) and generating thin `UniFFI` or native Rust bindings.

## Quick Start

### 1. JavaScript & TypeScript (Vitest / Jest)

#### Install

```bash
# For Vitest projects
npm install -D @archest/vitest vitest

# For Jest projects
npm install -D @archest/jest jest
```

#### Write Test (Vitest)

```typescript
import { parseProject, setupMatchers } from '@archest/vitest';
import { describe, expect, it } from 'vitest';

setupMatchers();

describe('Architecture Rules', () => {
  const project = parseProject({ exclude: ['**/*.test.ts'] });

  it('UI components must not access database logic directly', () => {
    const uiComponents = project.getFiles({ inFolder: 'components/ui' });
    expect(uiComponents).not.toDependOnFilesInFolder('database');
  });

  it('domain ports should be exported interfaces', () => {
    const ports = project.getTypes({ kind: 'interface', inFolder: 'domain' });
    expect(ports).toHaveModifier('export');
  });
});
```

#### Write Test (Jest)

```typescript
import { parseProject, setupMatchers } from '@archest/jest';

setupMatchers();

describe('Architecture Rules', () => {
  const project = parseProject({ exclude: ['**/*.test.ts'] });

  it('UI components must not access database logic directly', () => {
    const uiComponents = project.getFiles({ inFolder: 'components/ui' });
    expect(uiComponents).not.toDependOnFilesInFolder('database');
  });
});
```

#### Run

```bash
# For Vitest
vitest run architecture.test.ts

# For Jest
jest architecture.test.ts
```

### 2. JVM Environment (JUnit 6 / Kotest)

#### Install (Gradle Kotlin DSL)

Add the GitHub Packages Maven repository and your preferred test-runner adapter:

```kotlin
repositories {
    mavenCentral()
    maven { url = uri("https://maven.pkg.github.com/hinterdupfinger/archest") }
}

dependencies {
    // For JUnit 6 (Java or Kotlin)
    testImplementation("org.archest:archest-junit6:2.0.0")

    // Or for Kotest (Kotlin DSL)
    testImplementation("org.archest:archest-kotest:2.0.0")
}
```

#### Write Test (JUnit 6)

```java
import org.archest.core.*;
import org.archest.junit6.ArchestAssertions;
import org.junit.jupiter.api.Test;

public class ArchitectureTest {
    @Test
    public void testLayerBoundaries() {
        ArchestProject project = ArchestProject.scanDirectory(System.getProperty("user.dir"));

        FileLocator domain = project.getFiles(new FileQueryOptions().inFolder("src/main/java/com/example/domain"));
        ArchestAssertions.assertThat(domain).notToDependOnFilesInFolder("infrastructure");

        TypeLocator dtoRecords = project.getTypes(new TypeQueryOptions().kind("record").inFolder("dto"));
        ArchestAssertions.assertThat(dtoRecords).toResideInFolder("dto");
    }
}
```

#### Write Test (Kotest)

```kotlin
import io.kotest.core.spec.style.StringSpec
import org.archest.core.*
import org.archest.kotest.*

class ArchitectureSpec : StringSpec({
    val project = ArchestProject.scanDirectory(System.getProperty("user.dir"))

    "domain files should not depend on infrastructure" {
        val domain = project.getFiles(FileQueryOptions().inFolder("domain"))
        domain shouldNotDependOnFilesInFolder "infrastructure"
    }
})
```

#### Run

```bash
./gradlew test
```

## Repository Architecture

```text
archest/
├── crates/
│   ├── archest-ir/                 # Language-independent symbol & dependency graph IR
│   ├── archest-frontend-api/       # LanguageFrontend plugin trait & metric calculators
│   ├── frontends/
│   │   ├── archest-lang-ts/        # TS/JS/JSX/TSX + Vue/Svelte + native tsconfig resolver
│   │   └── archest-lang-jvm/       # Java & Kotlin grammars + package/wildcard resolver
│   ├── archest-engine/             # Workspace scanner, locators, cycles, slices, layers & rules
│   └── bindings/
│       ├── archest-napi/           # napi-rs addon for Node.js (@archest/core-rust)
│       └── archest-uniffi/         # UniFFI bindings for JVM (and future Python/Swift/Ruby SDKs)
├── packages/                       # Thin TypeScript SDKs (@archest/core, @archest/vitest, @archest/jest)
├── jvm/                            # Thin JVM SDKs (archest-core-java, archest-junit6, archest-kotest)
├── examples/                       # End-to-end sample projects (Basic, Jest, NestJS, Next.js, Vue)
└── docs/                           # Docusaurus documentation & TypeDoc API reference
```

## Documentation

For full API documentation, locators, matchers, and advanced guides (Cycle Detection, Slices, and Layered Architecture), visit the official documentation:

👉 **[Archest Documentation](https://hinterdupfinger.github.io/archest/)**

## 🤖 AI Agent Skill

Archest ships with an official Agent Skill for the [Vercel Labs open skills ecosystem](https://github.com/vercel-labs/skills).

By installing this skill, you can empower AI coding agents (such as Claude Code, Cursor, Windsurf, or Antigravity) with up-to-date knowledge for writing and maintaining Archest architecture tests:

```bash
npx skills add github.com/hinterdupfinger/archest/tree/main/skills/archest
```

## Examples

We provide several example projects demonstrating how to use Archest to enforce framework-specific conventions:

- [Basic Usage](./examples/basic-usage) & [Jest Usage](./examples/jest-usage) - Core dependency rules, slice cycle checks, and function/property assertions.
- [NestJS Usage](./examples/nestjs-usage) - Enforces `@Controller` and `@Injectable` decorators, strict N-Tier layer access, and readonly DTO properties.
- [Next.js Usage](./examples/nextjs-usage) - Enforces Hexagonal Ports & Adapters boundaries, `async` exported Server Actions, and pure dumb UI components.
- [Vue Usage](./examples/vue-usage) - Enforces exported `use*` composables, colocated GraphQL fragments, and store/GraphQL isolation for UI components.

## License

MIT
