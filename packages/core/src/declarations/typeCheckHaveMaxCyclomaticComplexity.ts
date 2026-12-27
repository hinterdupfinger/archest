import { nativeTypeCheckHaveMaxCyclomaticComplexity } from '@archest/core-rust';
import type { RuleResult } from '../types';
import type { TypeLocatorData } from './types';

export function typeCheckHaveMaxCyclomaticComplexity(
  locator: TypeLocatorData,
  max: number,
  isNot: boolean,
): RuleResult {
  const res =
    locator.archestProject && locator._itemRefs
      ? locator.archestProject.checkTypesMaxComplexity(
          locator._itemRefs,
          'Type',
          max,
          !!isNot,
        )
      : nativeTypeCheckHaveMaxCyclomaticComplexity(
          JSON.stringify(locator.types),
          false,
          'Type',
          max,
          !!isNot,
        );
  return {
    pass: res.pass,
    message: () => res.message,
  };
}
