import { nativeFileCheckMatchNamePattern } from '@archest/core-rust';
import type { RuleResult } from '../types';
import { serializePattern } from '../utils/serializePattern';
import type { FileLocatorData } from './types';

export function fileCheckMatchNamePattern(
  locator: FileLocatorData,
  pattern: string | RegExp,
  isNot: boolean,
): RuleResult {
  const { source, display } = serializePattern(pattern);
  const res =
    locator.archestProject && locator._fileIndices
      ? locator.archestProject.checkFilesMatchName(
          locator._fileIndices,
          source,
          display,
          !!isNot,
        )
      : nativeFileCheckMatchNamePattern(
          JSON.stringify(locator.files),
          source,
          display,
          !!isNot,
        );
  return {
    pass: res.pass,
    message: () => res.message,
  };
}
