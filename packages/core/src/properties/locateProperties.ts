import {
  type ArchestProject,
  nativeLocatePropertiesIndices,
} from '@archest/core-rust';
import type { ProjectData, PropertyData } from '../dto';
import { defineLazyLocatorProperties } from '../utils/defineLazyLocatorProperties';
import { serializePattern } from '../utils/serializePattern';
import type { PropertyLocatorData, PropertyQueryOptions } from './types';

export function locateProperties(
  properties: (PropertyData & { _filePath: string })[],
  projectData: ProjectData,
  options?: PropertyQueryOptions,
  archestProject?: ArchestProject,
  getProjectData?: () => ProjectData,
): PropertyLocatorData {
  const serializePropertyQuery = (opts: PropertyQueryOptions): string =>
    JSON.stringify({
      inFolder: opts.inFolder,
      matchNamePattern: opts.matchNamePattern
        ? serializePattern(opts.matchNamePattern).source
        : undefined,
    });

  if (archestProject) {
    const queryJson = options ? serializePropertyQuery(options) : undefined;
    const itemRefs = archestProject.locatePropertyRefs(queryJson);
    const result = {
      type: 'PropertyLocator' as const,
      properties: [] as (PropertyData & { _filePath: string })[],
      projectData,
    };
    return defineLazyLocatorProperties(
      result,
      { archestProject, _itemRefs: itemRefs },
      {
        properties: () => {
          const pd = getProjectData ? getProjectData() : projectData;
          return itemRefs.map((ref) => ({
            ...pd.files[ref.fileIdx].properties[ref.dtoIdx],
            _filePath: pd.files[ref.fileIdx].path,
          }));
        },
        projectData: () => (getProjectData ? getProjectData() : projectData),
      },
    );
  }

  if (!options) {
    return {
      type: 'PropertyLocator',
      properties,
      projectData,
    };
  }

  const indices = nativeLocatePropertiesIndices(
    JSON.stringify(properties),
    projectData?.projectRoot,
    serializePropertyQuery(options),
  );

  return {
    type: 'PropertyLocator',
    properties: indices.map((idx) => properties[idx]),
    projectData,
  };
}
