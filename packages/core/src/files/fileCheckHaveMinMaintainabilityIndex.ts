import { nativeFileCheckHaveMinMaintainabilityIndex } from '@archest/core-rust';
import type { RuleResult } from '../types';
import type { FileLocatorData } from './types';

export function fileCheckHaveMinMaintainabilityIndex(
  locator: FileLocatorData,
  min: number,
  isNot: boolean,
): RuleResult {
  const res =
    locator.archestProject && locator._fileIndices
      ? locator.archestProject.checkFilesMinMi(
          locator._fileIndices,
          min,
          !!isNot,
        )
      : nativeFileCheckHaveMinMaintainabilityIndex(
          JSON.stringify(locator.files),
          min,
          !!isNot,
        );
  return {
    pass: res.pass,
    message: () => res.message,
  };
}
