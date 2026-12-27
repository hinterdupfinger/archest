import type { ArchestProject } from '@archest/core-rust';
import type { ClassQueryOptions } from '../classes/types';
import type { TypeQueryOptions } from '../declarations/types';
import type { FileData, ProjectData } from '../dto';
import type { FunctionQueryOptions } from '../functions/types';

export interface FileLocatorData {
  type: 'FileLocator';
  files: FileData[];
  projectData: ProjectData;
  archestProject?: ArchestProject;
  _fileIndices?: number[];
}

/**
 * Options to filter files when querying the AST via `getFiles()`.
 */
export interface FileQueryOptions {
  /** Filters files to only include those residing in a specific folder path. */
  inFolder?: string;
  /** Filters files by a string or RegExp matching their file path. */
  matchNamePattern?: string | RegExp;
  /** Filters files to only include those containing a function matching the criteria. */
  withFunction?: FunctionQueryOptions;
  /** Filters files to only include those containing a class matching the criteria. */
  withClass?: ClassQueryOptions;
  /** Filters files to only include those containing a type declaration matching the criteria. */
  withType?: TypeQueryOptions;
}
