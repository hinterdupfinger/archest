import { nativeTypeCheckImplementInterface } from '@archest/core-rust';
import type { RuleResult } from '../types';
import type { ClassLocatorData } from './types';

export function classCheckImplementInterface(
  locator: ClassLocatorData,
  interfaceName: string,
  isNot: boolean,
): RuleResult {
  const res =
    locator.archestProject && locator._itemRefs
      ? locator.archestProject.checkTypesImplement(
          locator._itemRefs,
          'Class',
          interfaceName,
          !!isNot,
        )
      : nativeTypeCheckImplementInterface(
          JSON.stringify(locator.classes),
          true,
          'Class',
          interfaceName,
          !!isNot,
        );
  return {
    pass: res.pass,
    message: () => res.message,
  };
}
