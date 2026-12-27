import { nativeTypeCheckHaveModifier } from '@archest/core-rust';
import type { RuleResult } from '../types';
import type { TypeLocatorData } from './types';

export function typeCheckHaveModifier(
  locator: TypeLocatorData,
  modifierStr: string,
  isNot: boolean,
): RuleResult {
  const res =
    locator.archestProject && locator._itemRefs
      ? locator.archestProject.checkTypesHaveModifier(
          locator._itemRefs,
          'Type',
          modifierStr,
          !!isNot,
        )
      : nativeTypeCheckHaveModifier(
          JSON.stringify(locator.types),
          false,
          'Type',
          modifierStr,
          !!isNot,
        );
  return {
    pass: res.pass,
    message: () => res.message,
  };
}
