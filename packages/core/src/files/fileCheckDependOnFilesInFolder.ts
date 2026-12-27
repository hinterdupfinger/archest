import { nativeFileCheckDependOnFilesInFolder } from '@archest/core-rust';
import type { RuleResult } from '../types';
import type { FileLocatorData } from './types';

export function fileCheckDependOnFilesInFolder(
  locator: FileLocatorData,
  targetFolder: string,
  isNot: boolean,
): RuleResult {
  const res =
    locator.archestProject && locator._fileIndices
      ? locator.archestProject.checkFilesDependOnFolder(
          locator._fileIndices,
          targetFolder,
          !!isNot,
        )
      : nativeFileCheckDependOnFilesInFolder(
          JSON.stringify(locator.files),
          targetFolder,
          !!isNot,
        );
  return {
    pass: res.pass,
    message: () => res.message,
  };
}
