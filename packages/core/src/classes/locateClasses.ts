import {
  type ArchestProject,
  nativeLocateClassesIndices,
} from '@archest/core-rust';
import type { ClassData, ProjectData } from '../dto';
import { defineLazyLocatorProperties } from '../utils/defineLazyLocatorProperties';
import { serializePattern } from '../utils/serializePattern';
import type { ClassLocatorData, ClassQueryOptions } from './types';

export function locateClasses(
  classes: (ClassData & { _filePath: string })[],
  projectData: ProjectData,
  options?: ClassQueryOptions,
  archestProject?: ArchestProject,
  getProjectData?: () => ProjectData,
): ClassLocatorData {
  const serializeClassQuery = (opts: ClassQueryOptions): string =>
    JSON.stringify({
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
    const queryJson = options ? serializeClassQuery(options) : undefined;
    const itemRefs = archestProject.locateClassRefs(queryJson);
    const result = {
      type: 'ClassLocator' as const,
      classes: [] as (ClassData & { _filePath: string })[],
      projectData,
    };
    return defineLazyLocatorProperties(
      result,
      { archestProject, _itemRefs: itemRefs },
      {
        classes: () => {
          const pd = getProjectData ? getProjectData() : projectData;
          return itemRefs.map((ref) => ({
            ...pd.files[ref.fileIdx].classes[ref.dtoIdx],
            _filePath: pd.files[ref.fileIdx].path,
          }));
        },
        projectData: () => (getProjectData ? getProjectData() : projectData),
      },
    );
  }

  if (!options) {
    return {
      type: 'ClassLocator',
      classes,
      projectData,
    };
  }

  const indices = nativeLocateClassesIndices(
    JSON.stringify(classes),
    projectData?.projectRoot,
    serializeClassQuery(options),
  );

  return {
    type: 'ClassLocator',
    classes: indices.map((idx) => classes[idx]),
    projectData,
  };
}
