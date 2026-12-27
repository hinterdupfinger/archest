import { join } from 'node:path';
import { describe, expect, it } from 'vitest';
import { parseProject } from '../src/index';
import { setupMatchers } from '../src/matchers';

setupMatchers();

describe('@archest/vitest', () => {
  const project = parseProject({
    tsConfigFilePath: join(__dirname, '../../core/tsconfig.json'),
    exclude: [
      '**/*.test.ts',
      'src/testUtils.ts',
      'src/types.ts',
      'src/dto.ts',
      'src/index.ts',
    ],
  });

  describe('FileLocator (Dependency Checks)', () => {
    it('domain classes should not depend on test files', () => {
      const coreFiles = project.getFiles();
      expect(coreFiles).not.toDependOnFilesInFolder('test');
    });
  });

  describe('FunctionLocator (Declaration Checks)', () => {
    it('check functions should have export modifier', () => {
      const checkFunctions = project.getFunctions({
        matchNamePattern: /check/i,
      });
      expect(checkFunctions).toHaveModifier('export');
    });

    it('parseProject function should be exported', () => {
      const projectFunctions = project.getFunctions({
        matchNamePattern: /^parseProject$/,
      });
      expect(projectFunctions).toHaveModifier('export');
    });
  });

  describe('FileLocator (Pattern matching)', () => {
    it('src files should match the src pattern', () => {
      const srcFiles = project.getFiles({ inFolder: 'src' });
      expect(srcFiles).not.toDependOnFilesInFolder('matchers');
    });

    it('core classes should be free of cycles', () => {
      const coreFiles = project.getFiles();
      expect(coreFiles).toBeFreeOfCycles();
    });
  });

  describe('Layered Architecture', () => {
    it('should enforce strict internal layer dependencies', () => {
      const architecture = project
        .layeredArchitecture()
        .layer('Utils', 'utils')
        .layer(
          'Domains',
          '(classes|declarations|files|functions|properties|slices|layers|project)',
        )
        .layer('Root', 'src'); // src/index.ts is just under src

      // Utils should only be accessed by higher layers
      expect(
        architecture
          .whereLayer('Utils')
          .shouldOnlyBeAccessedBy('Domains', 'Root'),
      ).toPass();

      // Domains should only be accessed by Root
      expect(
        architecture.whereLayer('Domains').shouldOnlyBeAccessedBy('Root'),
      ).toPass();
    });
  });

  describe('Structural Metrics', () => {
    it('core files should have a reasonable cyclomatic complexity', () => {
      const coreFiles = project.getFiles();
      expect(coreFiles).toHaveMaxCyclomaticComplexity(200);
    });

    it('core files should have a minimum maintainability index', () => {
      const coreFiles = project.getFiles();
      expect(coreFiles).toHaveMinMaintainabilityIndex(5);
    });

    it('slices should maintain a reasonable distance from the main sequence', () => {
      const slices = project.getSlices('src/*');
      expect(slices).toHaveMaxDistanceFromMainSequence(1.0);
    });
  });

  describe('Granular Folder Structure', () => {
    it('functions should have a name matching their filename', () => {
      const coreFunctions = project.getFunctions({
        isTopLevel: true,
      });
      expect(coreFunctions).toHaveNameMatchingFileName();
    });

    it('files should have a maximum of 1 exported function', () => {
      const implementationFiles = project.getFiles({
        matchNamePattern: /^(?!.*(types|index|testUtils|dto)\.ts$).*\.ts$/,
      });
      expect(implementationFiles).toHaveMaxExportedFunctions(1);
    });
  });

  describe('Universal Type Declarations (getTypes)', () => {
    it('exported locator and query interfaces should have export modifier', () => {
      const coreInterfaces = project.getTypes({
        kind: 'interface',
      });
      expect(coreInterfaces).toHaveModifier('export');
    });
  });
});
