import { nativeTypeCheckExtend } from '@archest/core-rust';
import type { RuleResult } from '../types';
import type { ClassLocatorData } from './types';

export function classCheckExtendClass(
  locator: ClassLocatorData,
  className: string,
  isNot: boolean,
): RuleResult {
  const res =
    locator.archestProject && locator._itemRefs
      ? locator.archestProject.checkTypesExtend(
          locator._itemRefs,
          'Class',
          className,
          !!isNot,
        )
      : nativeTypeCheckExtend(
          JSON.stringify(locator.classes),
          true,
          'Class',
          className,
          !!isNot,
        );
  return {
    pass: res.pass,
    message: () => res.message,
  };
}
