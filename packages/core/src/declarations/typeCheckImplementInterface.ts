import { nativeTypeCheckImplementInterface } from '@archest/core-rust';
import type { RuleResult } from '../types';
import type { TypeLocatorData } from './types';

export function typeCheckImplementInterface(
  locator: TypeLocatorData,
  interfaceName: string,
  isNot: boolean,
): RuleResult {
  const res =
    locator.archestProject && locator._itemRefs
      ? locator.archestProject.checkTypesImplement(
          locator._itemRefs,
          'Type',
          interfaceName,
          !!isNot,
        )
      : nativeTypeCheckImplementInterface(
          JSON.stringify(locator.types),
          false,
          'Type',
          interfaceName,
          !!isNot,
        );
  return {
    pass: res.pass,
    message: () => res.message,
  };
}
