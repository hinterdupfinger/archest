import { nativeTypeCheckHaveNameMatchingFileName } from '@archest/core-rust';
import type { RuleResult } from '../types';
import type { TypeLocatorData } from './types';

export function typeCheckHaveNameMatchingFileName(
  locator: TypeLocatorData,
  isNot: boolean,
): RuleResult {
  const res =
    locator.archestProject && locator._itemRefs
      ? locator.archestProject.checkTypesNameMatchingFile(
          locator._itemRefs,
          'Type',
          !!isNot,
        )
      : nativeTypeCheckHaveNameMatchingFileName(
          JSON.stringify(locator.types),
          false,
          'Type',
          !!isNot,
        );
  return {
    pass: res.pass,
    message: () => res.message,
  };
}
