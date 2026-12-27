import { nativeTypeCheckHaveMaxCyclomaticComplexity } from '@archest/core-rust';
import type { RuleResult } from '../types';
import type { ClassLocatorData } from './types';

export function classCheckHaveMaxCyclomaticComplexity(
  locator: ClassLocatorData,
  max: number,
  isNot: boolean,
): RuleResult {
  const res =
    locator.archestProject && locator._itemRefs
      ? locator.archestProject.checkTypesMaxComplexity(
          locator._itemRefs,
          'Class',
          max,
          !!isNot,
        )
      : nativeTypeCheckHaveMaxCyclomaticComplexity(
          JSON.stringify(locator.classes),
          true,
          'Class',
          max,
          !!isNot,
        );
  return {
    pass: res.pass,
    message: () => res.message,
  };
}
