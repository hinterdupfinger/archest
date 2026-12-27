import type { ArchestProject } from '@archest/core-rust';
import type { FileData, ProjectData } from '../dto';

export interface SliceLocatorData {
  type: 'SliceLocator';
  rawPattern?: string;
  slicePattern: RegExp;
  sliceIds: Set<string>;
  sliceFiles: Map<string, FileData[]>;
  projectData: ProjectData;
  archestProject?: ArchestProject;
}
