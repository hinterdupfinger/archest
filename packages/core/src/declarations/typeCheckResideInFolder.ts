import { nativeTypeCheckResideInFolder } from '@archest/core-rust';
import type { RuleResult } from '../types';
import type { TypeLocatorData } from './types';

export function typeCheckResideInFolder(
  locator: TypeLocatorData,
  targetFolder: string,
  isNot: boolean,
): RuleResult {
  const res =
    locator.archestProject && locator._itemRefs
      ? locator.archestProject.checkTypesResideInFolder(
          locator._itemRefs,
          'Type',
          targetFolder,
          !!isNot,
        )
      : nativeTypeCheckResideInFolder(
          JSON.stringify(locator.types),
          false,
          'Type',
          targetFolder,
          !!isNot,
        );
  return {
    pass: res.pass,
    message: () => res.message,
  };
}
