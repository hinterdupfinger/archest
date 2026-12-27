import { nativeTypeCheckResideInFolder } from '@archest/core-rust';
import type { RuleResult } from '../types';
import type { ClassLocatorData } from './types';

export function classCheckResideInFolder(
  locator: ClassLocatorData,
  targetFolder: string,
  isNot: boolean,
): RuleResult {
  const res =
    locator.archestProject && locator._itemRefs
      ? locator.archestProject.checkTypesResideInFolder(
          locator._itemRefs,
          'Class',
          targetFolder,
          !!isNot,
        )
      : nativeTypeCheckResideInFolder(
          JSON.stringify(locator.classes),
          true,
          'Class',
          targetFolder,
          !!isNot,
        );
  return {
    pass: res.pass,
    message: () => res.message,
  };
}
