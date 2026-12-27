import { nativeFileCheckHaveMaxExportedFunctions } from '@archest/core-rust';
import type { RuleResult } from '../types';
import type { FileLocatorData } from './types';

export function fileCheckHaveMaxExportedFunctions(
  locator: FileLocatorData,
  max: number,
  isNot: boolean,
): RuleResult {
  const res =
    locator.archestProject && locator._fileIndices
      ? locator.archestProject.checkFilesMaxExports(
          locator._fileIndices,
          max,
          !!isNot,
        )
      : nativeFileCheckHaveMaxExportedFunctions(
          JSON.stringify(locator.files),
          max,
          !!isNot,
        );
  return {
    pass: res.pass,
    message: () => res.message,
  };
}
