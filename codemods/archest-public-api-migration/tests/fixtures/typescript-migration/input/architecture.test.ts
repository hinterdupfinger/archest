import {
  checkDependOnExternalModule,
  checkDependOnFilesInFolder,
  type FileQueryOptions,
} from '@archest/core';
import { ArchestProject, parseProjectRust } from '@archest/core-rust';
import { parseProject, setupMatchers } from '@archest/vitest';
import { expect, it } from 'vitest';

setupMatchers();

const customQuery: FileQueryOptions = {
  inFolder: 'controllers',
  hasClass: { withDecorator: 'Controller' },
  hasFunction: { isTopLevel: true },
};

it('migrates TS query options, rule checks, and core-rust calls', () => {
  const project = parseProject();
  const controllerFiles = project.getFiles({
    hasClass: { matchNamePattern: /Controller$/ },
  });

  if (customQuery.hasClass) {
    checkDependOnFilesInFolder(controllerFiles, 'services', false);
    checkDependOnExternalModule(controllerFiles, 'zod', true);
  }

  const layers = project
    .layeredArchitecture()
    .layer('Domain', 'domain')
    .whereLayer('Domain')
    .shouldNotAccessAnyLayer();
  expect(layers.check()).toPass();

  const nativeProj = ArchestProject.parse(['src/index.ts']);
  const rawJson = nativeProj.getProjectData();
  const legacyJson = parseProjectRust(['src/index.ts']);
  expect(rawJson).toBe(legacyJson);
});
