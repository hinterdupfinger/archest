import type { ArchestProject } from '@archest/core-rust';
import type { FileData, ProjectData } from '../dto';
import { defineLazyLocatorProperties } from '../utils/defineLazyLocatorProperties';
import type { SliceLocatorData } from './types';

export function locateSlices(
  sourceFiles: FileData[],
  projectData: ProjectData,
  pattern: string,
  archestProject?: ArchestProject,
  getProjectData?: () => ProjectData,
): SliceLocatorData {
  const escaped = pattern.replace(/[.+?^${}()|[\]\\]/g, '\\$&');
  const regexStr = escaped.replace(/\*/g, '([^/\\\\]+)');
  const slicePattern = new RegExp(regexStr);

  const computeSliceFiles = (files: FileData[]) => {
    const sliceIds = new Set<string>();
    const sliceFiles = new Map<string, FileData[]>();

    for (const sf of files) {
      const match = sf.path.match(slicePattern);
      if (match?.[1]) {
        const sliceId = match[1];
        sliceIds.add(sliceId);
        if (!sliceFiles.has(sliceId)) {
          sliceFiles.set(sliceId, []);
        }
        sliceFiles.get(sliceId)?.push(sf);
      }
    }

    return { sliceIds, sliceFiles };
  };

  if (archestProject) {
    const sliceIds = new Set(archestProject.locateSliceIds(pattern));
    const result: SliceLocatorData = {
      type: 'SliceLocator',
      rawPattern: pattern,
      slicePattern,
      sliceIds,
      sliceFiles: new Map<string, FileData[]>(),
      projectData,
    };
    return defineLazyLocatorProperties(
      result,
      { archestProject },
      {
        sliceFiles: () => {
          const pd = getProjectData ? getProjectData() : projectData;
          const files = pd.files.length > 0 ? pd.files : sourceFiles;
          return computeSliceFiles(files).sliceFiles;
        },
        projectData: () => (getProjectData ? getProjectData() : projectData),
      },
    );
  }

  const { sliceIds, sliceFiles } = computeSliceFiles(sourceFiles);

  return {
    type: 'SliceLocator',
    rawPattern: pattern,
    slicePattern,
    sliceIds,
    sliceFiles,
    projectData,
  };
}
