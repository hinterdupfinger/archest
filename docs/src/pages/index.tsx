import Link from '@docusaurus/Link';
import useDocusaurusContext from '@docusaurus/useDocusaurusContext';
import CodeBlock from '@theme/CodeBlock';
import Layout from '@theme/Layout';
import TabItem from '@theme/TabItem';
import Tabs from '@theme/Tabs';
import clsx from 'clsx';
import styles from './index.module.css';

function RustEngineIcon() {
  return (
    <svg
      xmlns="http://www.w3.org/2000/svg"
      viewBox="0 0 24 24"
      fill="none"
      stroke="currentColor"
      strokeWidth="2"
      strokeLinecap="round"
      strokeLinejoin="round"
      aria-hidden="true"
    >
      <rect x="4" y="4" width="16" height="16" rx="2" />
      <rect x="9" y="9" width="6" height="6" rx="1" />
      <path d="M9 1v3M15 1v3M9 20v3M15 20v3M20 9h3M20 15h3M1 9h3M1 15h3" />
    </svg>
  );
}

function MatchersShieldIcon() {
  return (
    <svg
      xmlns="http://www.w3.org/2000/svg"
      viewBox="0 0 24 24"
      fill="none"
      stroke="currentColor"
      strokeWidth="2"
      strokeLinecap="round"
      strokeLinejoin="round"
      aria-hidden="true"
    >
      <path d="M12 22s8-4 8-10V5l-8-3-8 3v7c0 6 8 10 8 10z" />
      <path d="m9 12 2 2 4-4" />
    </svg>
  );
}

function CycleGraphIcon() {
  return (
    <svg
      xmlns="http://www.w3.org/2000/svg"
      viewBox="0 0 24 24"
      fill="none"
      stroke="currentColor"
      strokeWidth="2"
      strokeLinecap="round"
      strokeLinejoin="round"
      aria-hidden="true"
    >
      <circle cx="6" cy="6" r="3" />
      <circle cx="18" cy="6" r="3" />
      <circle cx="12" cy="18" r="3" />
      <path d="M9 6h6M7.5 8.6 10.5 15.4M16.5 8.6 13.5 15.4" />
    </svg>
  );
}

function HomepageHeader() {
  const { siteConfig } = useDocusaurusContext();
  return (
    <header className={clsx('hero', styles.heroBanner)}>
      <div className={clsx('container', styles.heroContent)}>
        <div className={styles.heroText}>
          <h1 className={styles.brandTitle}>Archest</h1>
          <p className={styles.subtitle}>
            Enforce strict architectural boundaries directly in your test suites
            across TypeScript, JavaScript, Java, and Kotlin.
          </p>
          <div className={styles.buttons}>
            <Link className={styles.buttonPrimary} to="/docs/intro">
              Read the Docs
            </Link>
            <Link
              className={styles.buttonSecondary}
              href={
                (siteConfig.customFields?.githubUrl as string) ||
                'https://github.com/hinterdupfinger/archest'
              }
            >
              View on GitHub
            </Link>
          </div>
        </div>
        <div className={styles.heroCode}>
          <Tabs defaultValue="vitest" groupId="homepage-framework">
            <TabItem value="vitest" label="Vitest (TS)">
              <CodeBlock language="typescript" title="architecture.test.ts">
                {`import { parseProject, setupMatchers } from '@archest/vitest';
import { expect, it } from 'vitest';

setupMatchers();
const project = parseProject();

it('enforces clean architecture', () => {
  // 1. Strict Layer Boundaries
  const architecture = project.layeredArchitecture()
    .layer('Domain', 'domain')
    .layer('Application', 'application')
    .layer('Infrastructure', 'infrastructure');

  expect(
    architecture.whereLayer('Infrastructure')
      .shouldNotBeAccessedByAnyLayer()
      .check()
  ).toPass();

  // 2. Macro-Domain Cycle Detection
  const features = project.getSlices('src/features/*');
  expect(features).toBeFreeOfCycles();
});`}
              </CodeBlock>
            </TabItem>
            <TabItem value="jest" label="Jest (TS)">
              <CodeBlock language="typescript" title="architecture.test.ts">
                {`import { parseProject, setupMatchers } from '@archest/jest';
import { expect, it } from '@jest/globals';

setupMatchers();
const project = parseProject();

it('enforces clean architecture', () => {
  // 1. Strict Layer Boundaries
  const architecture = project.layeredArchitecture()
    .layer('Domain', 'domain')
    .layer('Application', 'application')
    .layer('Infrastructure', 'infrastructure');

  expect(
    architecture.whereLayer('Infrastructure')
      .shouldNotBeAccessedByAnyLayer()
      .check()
  ).toPass();

  // 2. Macro-Domain Cycle Detection
  const features = project.getSlices('src/features/*');
  expect(features).toBeFreeOfCycles();
});`}
              </CodeBlock>
            </TabItem>
            <TabItem value="junit6" label="JUnit 6 (Java)">
              <CodeBlock language="java" title="ArchitectureTest.java">
                {`package com.example;

import org.archest.junit6.*;
import org.junit.jupiter.api.extension.ExtendWith;

@ExtendWith(ArchestExtension.class)
@AnalyzeClasses(packages = "com.example")
public class ArchitectureTest {

    @ArchTest
    public static final ArchestRule repositoryShouldNotDependOnController =
        ArchestRules.classes()
            .matching(".*Repository")
            .shouldNotDependOn(".*Controller");

    @ArchTest
    public static final ArchestRule packageShouldBeFreeOfCycles =
        ArchestRules.files()
            .matching(".*")
            .shouldBeFreeOfCycles();
}`}
              </CodeBlock>
            </TabItem>
            <TabItem value="kotest" label="Kotest (Kotlin)">
              <CodeBlock language="kotlin" title="ArchitectureSpec.kt">
                {`package com.example

import io.kotest.core.spec.style.StringSpec
import org.archest.core.*
import org.archest.kotest.*

class ArchitectureSpec : StringSpec({
    "enforces clean architecture boundaries" {
        val project = ArchestProject.parse(sourceFiles)

        val domainFiles = project.getFiles(FileQueryOptions().inFolder("domain"))
        domainFiles shouldNotDependOnFilesInFolder "controllers"
        domainFiles.shouldBeFreeOfCycles()
    }
})`}
              </CodeBlock>
            </TabItem>
          </Tabs>
        </div>
      </div>
    </header>
  );
}

function Features() {
  return (
    <section className={styles.featuresSection}>
      <div className="container">
        <div className={styles.featuresGrid}>
          <div className={styles.featureCard}>
            <div className={styles.featureIcon}>
              <RustEngineIcon />
            </div>
            <h3 className={styles.featureTitle}>Native Rust Engine</h3>
            <p>
              Parses TypeScript, JavaScript, Vue, Svelte, Java, and Kotlin ASTs
              at native speed using Rust, tree-sitter, and Oxc tsrs—decoupled
              from legacy TypeScript compiler APIs.
            </p>
          </div>
          <div className={styles.featureCard}>
            <div className={styles.featureIcon}>
              <MatchersShieldIcon />
            </div>
            <h3 className={styles.featureTitle}>Multi-Framework Matchers</h3>
            <p>
              First-class assertion matchers for Vitest, Jest, JUnit 6, and
              Kotest so architectural boundaries run right alongside your
              existing unit test suites.
            </p>
          </div>
          <div className={styles.featureCard}>
            <div className={styles.featureIcon}>
              <CycleGraphIcon />
            </div>
            <h3 className={styles.featureTitle}>Graph & Cycle Detection</h3>
            <p>
              Traverses your project dependency graph to catch circular imports,
              layer violations, and coupling drift at both file and domain-slice
              levels.
            </p>
          </div>
        </div>
      </div>
    </section>
  );
}

function Installation() {
  return (
    <section className={styles.installSection}>
      <div className="container">
        <h2 className={styles.installTitle}>Install in Seconds</h2>
        <Tabs defaultValue="pnpm" groupId="package-install">
          <TabItem value="pnpm" label="pnpm">
            <CodeBlock language="bash">
              {`# For Vitest\npnpm add -D @archest/vitest\n\n# For Jest\npnpm add -D @archest/jest`}
            </CodeBlock>
          </TabItem>
          <TabItem value="npm" label="npm">
            <CodeBlock language="bash">
              {`# For Vitest\nnpm install --save-dev @archest/vitest\n\n# For Jest\nnpm install --save-dev @archest/jest`}
            </CodeBlock>
          </TabItem>
          <TabItem value="yarn" label="Yarn">
            <CodeBlock language="bash">
              {`# For Vitest\nyarn add -D @archest/vitest\n\n# For Jest\nyarn add -D @archest/jest`}
            </CodeBlock>
          </TabItem>
          <TabItem value="gradle" label="Gradle (Kotlin)">
            <CodeBlock language="kotlin">
              {`// For JUnit 6\ntestImplementation("org.archest:archest-junit6:2.0.0")\n\n// For Kotest\ntestImplementation("org.archest:archest-kotest:2.0.0")`}
            </CodeBlock>
          </TabItem>
          <TabItem value="gradle-groovy" label="Gradle (Groovy)">
            <CodeBlock language="groovy">
              {`// For JUnit 6\ntestImplementation 'org.archest:archest-junit6:2.0.0'\n\n// For Kotest\ntestImplementation 'org.archest:archest-kotest:2.0.0'`}
            </CodeBlock>
          </TabItem>
          <TabItem value="maven" label="Maven">
            <CodeBlock language="xml">
              {`<!-- For JUnit 6 -->\n<dependency>\n    <groupId>org.archest</groupId>\n    <artifactId>archest-junit6</artifactId>\n    <version>2.0.0</version>\n    <scope>test</scope>\n</dependency>\n\n<!-- For Kotest -->\n<dependency>\n    <groupId>org.archest</groupId>\n    <artifactId>archest-kotest</artifactId>\n    <version>2.0.0</version>\n    <scope>test</scope>\n</dependency>`}
            </CodeBlock>
          </TabItem>
        </Tabs>
      </div>
    </section>
  );
}

export default function Home() {
  return (
    <Layout
      title="Architecture Testing for TypeScript, JavaScript, Java & Kotlin"
      description="Native Rust-powered architectural boundary testing for Vitest, Jest, JUnit 6, and Kotest"
    >
      <HomepageHeader />
      <main>
        <Features />
        <Installation />
      </main>
    </Layout>
  );
}
