import { nativeFileCheckDependOnExternalModule } from '@archest/core-rust';
import type { RuleResult } from '../types';
import { serializePattern } from '../utils/serializePattern';
import type { FileLocatorData } from './types';

export function fileCheckDependOnExternalModule(
  locator: FileLocatorData,
  moduleName: string | RegExp,
  isNot: boolean,
): RuleResult {
  const { source, display } = serializePattern(moduleName);
  const res =
    locator.archestProject && locator._fileIndices
      ? locator.archestProject.checkFilesDependOnExternal(
          locator._fileIndices,
          source,
          display,
          !!isNot,
        )
      : nativeFileCheckDependOnExternalModule(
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
