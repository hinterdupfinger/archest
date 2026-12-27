import { nativeTypeCheckExtend } from '@archest/core-rust';
import type { RuleResult } from '../types';
import type { TypeLocatorData } from './types';

export function typeCheckExtendClass(
  locator: TypeLocatorData,
  baseName: string,
  isNot: boolean,
): RuleResult {
  const res =
    locator.archestProject && locator._itemRefs
      ? locator.archestProject.checkTypesExtend(
          locator._itemRefs,
          'Type',
          baseName,
          !!isNot,
        )
      : nativeTypeCheckExtend(
          JSON.stringify(locator.types),
          false,
          'Type',
          baseName,
          !!isNot,
        );
  return {
    pass: res.pass,
    message: () => res.message,
  };
}
