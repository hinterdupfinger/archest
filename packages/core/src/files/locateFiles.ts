import {
  type ArchestProject,
  nativeLocateFilesIndices,
} from '@archest/core-rust';
import type { FileData, ProjectData } from '../dto';
import { defineLazyLocatorProperties } from '../utils/defineLazyLocatorProperties';
import { serializePattern } from '../utils/serializePattern';
import type { FileLocatorData, FileQueryOptions } from './types';

export function locateFiles(
  sourceFiles: FileData[],
  projectData: ProjectData,
  archestProject?: ArchestProject,
  options?: FileQueryOptions,
  getProjectData?: () => ProjectData,
): FileLocatorData {
  const serializeFileQuery = (opts: FileQueryOptions): string =>
    JSON.stringify({
      inFolder: opts.inFolder,
      matchNamePattern: opts.matchNamePattern
        ? serializePattern(opts.matchNamePattern).source
        : undefined,
      withFunction: opts.withFunction
        ? {
            inFolder: opts.withFunction.inFolder,
            matchNamePattern: opts.withFunction.matchNamePattern
              ? serializePattern(opts.withFunction.matchNamePattern).source
              : undefined,
            isTopLevel: opts.withFunction.isTopLevel,
          }
        : undefined,
      withClass: opts.withClass
        ? {
            inFolder: opts.withClass.inFolder,
            matchNamePattern: opts.withClass.matchNamePattern
              ? serializePattern(opts.withClass.matchNamePattern).source
              : undefined,
            withDecorator: opts.withClass.withDecorator,
            extending: opts.withClass.extending,
            implementing: opts.withClass.implementing,
            havingModifier: opts.withClass.havingModifier,
          }
        : undefined,
      withType: opts.withType
        ? {
            kind: opts.withType.kind,
            inFolder: opts.withType.inFolder,
            matchNamePattern: opts.withType.matchNamePattern
              ? serializePattern(opts.withType.matchNamePattern).source
              : undefined,
            withDecorator: opts.withType.withDecorator,
            extending: opts.withType.extending,
            implementing: opts.withType.implementing,
            havingModifier: opts.withType.havingModifier,
          }
        : undefined,
    });

  if (archestProject) {
    const queryJson = options ? serializeFileQuery(options) : undefined;
    const fileIndices = archestProject.locateFileIndices(queryJson);
    const result = {
      type: 'FileLocator' as const,
      files: [] as FileData[],
      projectData,
    };
    return defineLazyLocatorProperties(
      result,
      { archestProject, _fileIndices: fileIndices },
      {
        files: () => {
          const pd = getProjectData ? getProjectData() : projectData;
          const base = pd.files.length > 0 ? pd.files : sourceFiles;
          return fileIndices.map((idx) => base[idx]);
        },
        projectData: () => (getProjectData ? getProjectData() : projectData),
      },
    );
  }

  let filtered = sourceFiles;
  if (options) {
    const indices = nativeLocateFilesIndices(
      JSON.stringify(sourceFiles),
      projectData?.projectRoot,
      serializeFileQuery(options),
    );
    filtered = indices.map((idx) => sourceFiles[idx]);
  }

  return {
    type: 'FileLocator',
    files: filtered,
    projectData,
  };
}
