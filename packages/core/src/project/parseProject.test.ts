import { describe, expect, it, vi } from 'vitest';
import { typeCheckHaveModifier } from '../declarations/typeCheckHaveModifier';
import { fileCheckBeFreeOfCycles } from '../files/fileCheckBeFreeOfCycles';
import { fileCheckDependOnFilesInFolder } from '../files/fileCheckDependOnFilesInFolder';
import { functionCheckHaveModifier } from '../functions/functionCheckHaveModifier';
import { sliceCheckBeFreeOfCycles } from '../slices/sliceCheckBeFreeOfCycles';
import { parseProject } from './parseProject';

describe('parseProject', () => {
  it('should parse the current project correctly', () => {
    const project = parseProject();
    expect(project).toHaveProperty('getFiles');
    expect(project).toHaveProperty('getClasses');
    expect(project).toHaveProperty('getTypes');
    expect(project).toHaveProperty('getFunctions');
    expect(project).toHaveProperty('layeredArchitecture');
    expect(project).toHaveProperty('getSlices');

    const coreFiles = project.getFiles({ inFolder: 'src' });
    expect(coreFiles.files.length).toBeGreaterThan(0);
    expect(coreFiles.type).toBe('FileLocator');
  });

  it('should evaluate locators and rules zero-copy without serializing ProjectData JSON', () => {
    const jsonParseSpy = vi.spyOn(JSON, 'parse');
    try {
      const project = parseProject();
      const srcFiles = project.getFiles({ inFolder: 'src' });
      const interfaces = project.getTypes({ kind: 'interface' });
      const fns = project.getFunctions({
        matchNamePattern: /^parseProject$/,
        isTopLevel: true,
      });
      const slices = project.getSlices('src/*');
      const arch = project
        .layeredArchitecture()
        .layer('Utils', 'utils')
        .layer('Project', 'project')
        .layer('Root', 'src')
        .whereLayer('Project')
        .shouldOnlyBeAccessedBy('Root');

      expect(
        fileCheckDependOnFilesInFolder(srcFiles, 'nonexistent', true).pass,
      ).toBe(true);
      expect(fileCheckBeFreeOfCycles(srcFiles, false).pass).toBe(true);
      expect(typeCheckHaveModifier(interfaces, 'export', false).pass).toBe(
        true,
      );
      expect(functionCheckHaveModifier(fns, 'export', false).pass).toBe(true);
      expect(sliceCheckBeFreeOfCycles(slices, false).pass).toBe(true);
      expect(arch.check().pass).toBe(true);

      // Zero JSON.parse calls occurred across parseProject, all 6 locators, and all rule checks!
      expect(jsonParseSpy).not.toHaveBeenCalled();

      // Lazy DTO projection still materializes on demand when explicitly read
      expect(srcFiles.files.length).toBeGreaterThan(0);
      expect(interfaces.types.length).toBeGreaterThan(0);
      expect(jsonParseSpy).toHaveBeenCalledTimes(1);
    } finally {
      jsonParseSpy.mockRestore();
    }
  });
});
