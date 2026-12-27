import {
  type ArchestProject,
  nativeLocateTypesIndices,
} from '@archest/core-rust';
import type { ProjectData, TypeData } from '../dto';
import { defineLazyLocatorProperties } from '../utils/defineLazyLocatorProperties';
import { serializePattern } from '../utils/serializePattern';
import type { TypeLocatorData, TypeQueryOptions } from './types';

export function locateTypes(
  types: (TypeData & { _filePath: string })[],
  projectData: ProjectData,
  options?: TypeQueryOptions,
  archestProject?: ArchestProject,
  getProjectData?: () => ProjectData,
): TypeLocatorData {
  const serializeTypeQuery = (opts: TypeQueryOptions): string =>
    JSON.stringify({
      kind: opts.kind,
      inFolder: opts.inFolder,
      matchNamePattern: opts.matchNamePattern
        ? serializePattern(opts.matchNamePattern).source
        : undefined,
      withDecorator: opts.withDecorator,
      extending: opts.extending,
      implementing: opts.implementing,
      havingModifier: opts.havingModifier,
    });

  if (archestProject) {
    const queryJson = options ? serializeTypeQuery(options) : undefined;
    const itemRefs = archestProject.locateTypeRefs(queryJson);
    const result = {
      type: 'TypeLocator' as const,
      types: [] as (TypeData & { _filePath: string })[],
      projectData,
    };
    return defineLazyLocatorProperties(
      result,
      { archestProject, _itemRefs: itemRefs },
      {
        types: () => {
          const pd = getProjectData ? getProjectData() : projectData;
          return itemRefs.map((ref) => ({
            ...(pd.files[ref.fileIdx].types || [])[ref.dtoIdx],
            _filePath: pd.files[ref.fileIdx].path,
          }));
        },
        projectData: () => (getProjectData ? getProjectData() : projectData),
      },
    );
  }

  if (!options) {
    return {
      type: 'TypeLocator',
      types,
      projectData,
    };
  }

  const indices = nativeLocateTypesIndices(
    JSON.stringify(types),
    projectData?.projectRoot,
    serializeTypeQuery(options),
  );

  return {
    type: 'TypeLocator',
    types: indices.map((idx) => types[idx]),
    projectData,
  };
}
