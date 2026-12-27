import { type Edit, parse, type SgNode } from 'codemod/ast-grep';
import { forEachFile, step } from 'codemod/workflow';

const TS_JS_FILES = {
  include: [
    '**/*.ts',
    '**/*.tsx',
    '**/*.mts',
    '**/*.cts',
    '**/*.js',
    '**/*.jsx',
    '**/*.mjs',
    '**/*.cjs',
  ],
  exclude: [
    '**/node_modules/**',
    '**/dist/**',
    '**/build/**',
    '**/.docusaurus/**',
  ],
  containing: '@archest/',
};

const JVM_FILES = {
  include: ['**/*.java', '**/*.kt'],
  exclude: ['**/build/**', '**/target/**', '**/.gradle/**'],
  containing: 'org.archest',
};

const JS_RULE_RENAMES: Readonly<Record<string, string>> = {
  checkDependOnFilesInFolder: 'fileCheckDependOnFilesInFolder',
  checkDependOnExternalModule: 'fileCheckDependOnExternalModule',
};

const QUERY_OPTION_RENAMES: Readonly<Record<string, string>> = {
  hasClass: 'withClass',
  hasFunction: 'withFunction',
};

const JVM_METHOD_RENAMES: Readonly<Record<string, string>> = {
  hasClass: 'withClass',
  hasFunction: 'withFunction',
  getHasClass: 'getWithClass',
  getHasFunction: 'getWithFunction',
  checkDependOnFilesInFolder: 'fileCheckDependOnFilesInFolder',
  checkDependOnExternalModule: 'fileCheckDependOnExternalModule',
  shouldNotAccessAnyLayer: 'shouldNotBeAccessedByAnyLayer',
};

export default async function main() {
  await step(
    'Migrate TypeScript & JavaScript Archest APIs',
    forEachFile(TS_JS_FILES, (file) => {
      const rootNode = parse(file).root();
      const importsArchest = rootNode
        .findAll({
          rule: {
            any: [
              { kind: 'import_statement' },
              { kind: 'export_statement' },
              { pattern: 'require($MOD)' },
            ],
          },
        })
        .some((stmt) => stmt.text().includes('@archest/'));
      if (!importsArchest) return;

      const usesCoreRust = rootNode
        .findAll({
          rule: {
            any: [
              { kind: 'import_statement' },
              { kind: 'export_statement' },
              { pattern: 'require($MOD)' },
            ],
          },
        })
        .some((stmt) => stmt.text().includes('@archest/core-rust'));

      const edits: Edit[] = [];
      const editedKeys = new Set<string>();
      const pushEdit = (target: SgNode, replacement: string) => {
        const key = target.key();
        if (editedKeys.has(key)) return;
        editedKeys.add(key);
        edits.push(target.replace(replacement));
      };

      // 1. Object literal properties in FileQueryOptions: `{ hasClass: ... }` -> `{ withClass: ... }`
      for (const pairNode of rootNode.findAll({ rule: { kind: 'pair' } })) {
        const keyNode = pairNode.child(0);
        if (keyNode?.kind() !== 'property_identifier') continue;
        const mapped = QUERY_OPTION_RENAMES[keyNode.text()];
        if (mapped) {
          pushEdit(keyNode, mapped);
        }
      }

      // 2. Shorthand object properties: `{ hasClass }` -> `{ withClass: hasClass }`
      for (const shorthand of rootNode.findAll({
        rule: { kind: 'shorthand_property_identifier' },
      })) {
        const original = shorthand.text();
        const mapped = QUERY_OPTION_RENAMES[original];
        if (mapped) {
          pushEdit(shorthand, `${mapped}: ${original}`);
        }
      }

      // 3. Property signatures in custom wrapper types: `hasClass?: ClassQueryOptions`
      for (const propSig of rootNode.findAll({
        rule: { kind: 'property_signature' },
      })) {
        const nameNode = propSig.child(0);
        if (nameNode?.kind() !== 'property_identifier') continue;
        const mapped = QUERY_OPTION_RENAMES[nameNode.text()];
        if (mapped) {
          pushEdit(nameNode, mapped);
        }
      }

      // 4. Member expressions: `options.hasClass`, `layer.shouldNotAccessAnyLayer()`, and `@archest/core-rust` `.getProjectData()`
      for (const member of rootNode.findAll({
        rule: { kind: 'member_expression' },
      })) {
        const children = member.children();
        const propNode = children[children.length - 1];
        if (propNode?.kind() !== 'property_identifier') continue;
        const propName = propNode.text();

        const mappedQueryOpt = QUERY_OPTION_RENAMES[propName];
        if (mappedQueryOpt) {
          pushEdit(propNode, mappedQueryOpt);
        } else if (propName === 'shouldNotAccessAnyLayer') {
          pushEdit(propNode, 'shouldNotBeAccessedByAnyLayer');
        } else if (usesCoreRust && propName === 'getProjectData') {
          pushEdit(propNode, 'projectData');
        }
      }

      // 5. Legacy `parseProjectRust(files)` call & import migration
      if (usesCoreRust) {
        for (const legacyCall of rootNode.findAll({
          rule: { pattern: 'parseProjectRust($FILES)' },
        })) {
          const filesArg = legacyCall.getMatch('FILES')?.text();
          if (filesArg) {
            pushEdit(
              legacyCall,
              `ArchestProject.parse(${filesArg}).projectData()`,
            );
          }
        }

        for (const importStmt of rootNode.findAll({
          rule: { kind: 'import_statement' },
        })) {
          if (!importStmt.text().includes('@archest/core-rust')) continue;
          const namedImports = importStmt.find({
            rule: { kind: 'named_imports' },
          });
          if (!namedImports) continue;

          const specs = namedImports.findAll({
            rule: { kind: 'import_specifier' },
          });
          const hasLegacySpec = specs.some(
            (spec) => spec.child(0)?.text() === 'parseProjectRust',
          );
          if (!hasLegacySpec) continue;

          const nextSpecTexts: string[] = [];
          let hasArchestProject = false;
          for (const spec of specs) {
            const firstName = spec.child(0)?.text();
            if (firstName === 'parseProjectRust') continue;
            if (firstName === 'ArchestProject') hasArchestProject = true;
            nextSpecTexts.push(spec.text());
          }
          if (!hasArchestProject) {
            nextSpecTexts.unshift('ArchestProject');
          }
          pushEdit(namedImports, `{ ${nextSpecTexts.join(', ')} }`);
        }
      }

      // 6. Core rule function identifiers (`checkDependOn*` -> `fileCheckDependOn*`)
      for (const ident of rootNode.findAll({ rule: { kind: 'identifier' } })) {
        const mapped = JS_RULE_RENAMES[ident.text()];
        if (!mapped) continue;

        const parent = ident.parent();
        // If `import { checkDependOnFilesInFolder }`, expand to preserve local alias ONLY when no alias exists?
        // No: renaming both the import and all call-site identifiers updates the whole file cleanly!
        // If `import { checkDependOnFilesInFolder as customAlias }`, only `child(0)` is `checkDependOnFilesInFolder`,
        // while `customAlias` is untouched — so `customAlias(...)` continues working too!
        if (
          parent?.kind() === 'import_specifier' &&
          parent.children().length > 1 &&
          parent.child(0)?.key() !== ident.key()
        ) {
          continue;
        }
        pushEdit(ident, mapped);
      }

      if (edits.length === 0) return;
      file.write(rootNode.commitEdits(edits, { overlaps: 'first-wins' }));
    }),
  );

  await step(
    'Migrate JVM (Java & Kotlin) Archest APIs',
    forEachFile(JVM_FILES, (file) => {
      const isKotlin = file.path.endsWith('.kt');
      const lang = isKotlin ? 'kotlin' : 'java';
      const importKind = isKotlin ? 'import_header' : 'import_declaration';
      const identKind = isKotlin ? 'simple_identifier' : 'identifier';

      const rootNode = parse(file, { language: lang }).root();
      const importsArchest = rootNode
        .findAll({ rule: { kind: importKind } })
        .some((imp) => imp.text().includes('org.archest'));
      if (!importsArchest) return;

      const edits: Edit[] = [];
      const editedKeys = new Set<string>();

      for (const node of rootNode.findAll({ rule: { kind: identKind } })) {
        const name = node.text();
        const mapped = JVM_METHOD_RENAMES[name];
        if (!mapped) continue;

        const parentKind = node.parent()?.kind() ?? '';
        const isDeclarationName =
          parentKind === 'class_declaration' ||
          parentKind === 'variable_declarator' ||
          parentKind === 'formal_parameter' ||
          parentKind === 'parameter';
        if (isDeclarationName) continue;

        const key = node.key();
        if (editedKeys.has(key)) continue;
        editedKeys.add(key);
        edits.push(node.replace(mapped));
      }

      if (edits.length === 0) return;
      file.write(rootNode.commitEdits(edits, { overlaps: 'first-wins' }));
    }),
  );
}
