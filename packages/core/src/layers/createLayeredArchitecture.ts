import type { ArchestProject } from '@archest/core-rust';
import type { FileData, ProjectData } from '../dto';
import { defineLazyLocatorProperties } from '../utils/defineLazyLocatorProperties';
import type { LayerConstraintSpec, LayeredArchitectureData } from './types';

export function createLayeredArchitecture(
  files: FileData[],
  projectData: ProjectData,
  archestProject?: ArchestProject,
  getProjectData?: () => ProjectData,
): LayeredArchitectureData {
  const result: LayeredArchitectureData = {
    type: 'LayeredArchitecture',
    files,
    layers: new Map<string, string>(),
    assertions: [],
    projectData,
  };

  if (archestProject) {
    const constraints: LayerConstraintSpec[] = [];
    return defineLazyLocatorProperties(
      result,
      { archestProject, _constraints: constraints },
      getProjectData
        ? {
            files: () => getProjectData().files,
            projectData: () => getProjectData(),
          }
        : {},
    );
  }

  return result;
}
