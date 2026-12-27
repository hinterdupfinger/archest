import {
  type ArchestProject,
  nativeLocateFunctionsIndices,
} from '@archest/core-rust';
import type { FunctionData, ProjectData } from '../dto';
import { defineLazyLocatorProperties } from '../utils/defineLazyLocatorProperties';
import { serializePattern } from '../utils/serializePattern';
import type { FunctionLocatorData, FunctionQueryOptions } from './types';

export function locateFunctions(
  functions: (FunctionData & { _filePath: string })[],
  projectData: ProjectData,
  options?: FunctionQueryOptions,
  archestProject?: ArchestProject,
  getProjectData?: () => ProjectData,
): FunctionLocatorData {
  const serializeFunctionQuery = (opts: FunctionQueryOptions): string =>
    JSON.stringify({
      inFolder: opts.inFolder,
      matchNamePattern: opts.matchNamePattern
        ? serializePattern(opts.matchNamePattern).source
        : undefined,
      isTopLevel: opts.isTopLevel,
    });

  if (archestProject) {
    const queryJson = options ? serializeFunctionQuery(options) : undefined;
    const itemRefs = archestProject.locateFunctionRefs(queryJson);
    const result = {
      type: 'FunctionLocator' as const,
      functions: [] as (FunctionData & { _filePath: string })[],
      projectData,
    };
    return defineLazyLocatorProperties(
      result,
      { archestProject, _itemRefs: itemRefs },
      {
        functions: () => {
          const pd = getProjectData ? getProjectData() : projectData;
          return itemRefs.map((ref) => ({
            ...pd.files[ref.fileIdx].functions[ref.dtoIdx],
            _filePath: pd.files[ref.fileIdx].path,
          }));
        },
        projectData: () => (getProjectData ? getProjectData() : projectData),
      },
    );
  }

  if (!options) {
    return {
      type: 'FunctionLocator',
      functions,
      projectData,
    };
  }

  const indices = nativeLocateFunctionsIndices(
    JSON.stringify(functions),
    projectData?.projectRoot,
    serializeFunctionQuery(options),
  );

  return {
    type: 'FunctionLocator',
    functions: indices.map((idx) => functions[idx]),
    projectData,
  };
}
