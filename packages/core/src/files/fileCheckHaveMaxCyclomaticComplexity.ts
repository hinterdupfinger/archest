import { nativeFileCheckHaveMaxCyclomaticComplexity } from '@archest/core-rust';
import type { RuleResult } from '../types';
import type { FileLocatorData } from './types';

export function fileCheckHaveMaxCyclomaticComplexity(
  locator: FileLocatorData,
  max: number,
  isNot: boolean,
): RuleResult {
  const res =
    locator.archestProject && locator._fileIndices
      ? locator.archestProject.checkFilesMaxComplexity(
          locator._fileIndices,
          max,
          !!isNot,
        )
      : nativeFileCheckHaveMaxCyclomaticComplexity(
          JSON.stringify(locator.files),
          max,
          !!isNot,
        );
  return {
    pass: res.pass,
    message: () => res.message,
  };
}
