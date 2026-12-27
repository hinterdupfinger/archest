import { nativeTypeCheckHaveNameMatchingFileName } from '@archest/core-rust';
import type { RuleResult } from '../types';
import type { ClassLocatorData } from './types';

export function classCheckHaveNameMatchingFileName(
  locator: ClassLocatorData,
  isNot: boolean,
): RuleResult {
  const res =
    locator.archestProject && locator._itemRefs
      ? locator.archestProject.checkTypesNameMatchingFile(
          locator._itemRefs,
          'Class',
          !!isNot,
        )
      : nativeTypeCheckHaveNameMatchingFileName(
          JSON.stringify(locator.classes),
          true,
          'Class',
          !!isNot,
        );
  return {
    pass: res.pass,
    message: () => res.message,
  };
}
