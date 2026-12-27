import { describe, expect, it } from 'vitest';
import type { ProjectData } from '../dto';
import { fileCheckDependOnFilesInFolder } from './fileCheckDependOnFilesInFolder';
import type { FileLocatorData } from './types';

describe('fileCheckDependOnFilesInFolder', () => {
  const mockProjectData: ProjectData = {
    files: [
      {
        path: '/repo/src/controllers/UserController.ts',
        dependencies: ['/repo/src/services/UserService.ts'],
        classes: [],
        functions: [],
        properties: [],
      },
    ],
  };

  const locator: FileLocatorData = {
    type: 'FileLocator',
    projectData: mockProjectData,
    files: mockProjectData.files,
  };

  it('passes when files depend on target folder', () => {
    const result = fileCheckDependOnFilesInFolder(locator, 'services', false);
    expect(result.pass).toBe(true);
  });

  it('fails when negated and files depend on target folder', () => {
    const result = fileCheckDependOnFilesInFolder(locator, 'services', true);
    expect(result.pass).toBe(false);
  });
});
