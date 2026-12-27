import {
  fileCheckDependOnExternalModule,
  fileCheckDependOnFilesInFolder,
  type FileQueryOptions,
} from '@archest/core';
import { ArchestProject } from '@archest/core-rust';
import { parseProject, setupMatchers } from '@archest/vitest';
import { expect, it } from 'vitest';

setupMatchers();

const customQuery: FileQueryOptions = {
  inFolder: 'controllers',
  withClass: { withDecorator: 'Controller' },
  withFunction: { isTopLevel: true },
};

it('migrates TS query options, rule checks, and core-rust calls', () => {
  const project = parseProject();
  const controllerFiles = project.getFiles({
    withClass: { matchNamePattern: /Controller$/ },
  });

  if (customQuery.withClass) {
    fileCheckDependOnFilesInFolder(controllerFiles, 'services', false);
    fileCheckDependOnExternalModule(controllerFiles, 'zod', true);
  }

  const layers = project
    .layeredArchitecture()
    .layer('Domain', 'domain')
    .whereLayer('Domain')
    .shouldNotBeAccessedByAnyLayer();
  expect(layers.check()).toPass();

  const nativeProj = ArchestProject.parse(['src/index.ts']);
  const rawJson = nativeProj.projectData();
  const legacyJson = ArchestProject.parse(['src/index.ts']).projectData();
  expect(rawJson).toBe(legacyJson);
});
