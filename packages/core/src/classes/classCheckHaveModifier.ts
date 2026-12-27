import { nativeTypeCheckHaveModifier } from '@archest/core-rust';
import type { RuleResult } from '../types';
import type { ClassLocatorData } from './types';

export function classCheckHaveModifier(
  locator: ClassLocatorData,
  modifierStr: string,
  isNot: boolean,
): RuleResult {
  const res =
    locator.archestProject && locator._itemRefs
      ? locator.archestProject.checkTypesHaveModifier(
          locator._itemRefs,
          'Class',
          modifierStr,
          !!isNot,
        )
      : nativeTypeCheckHaveModifier(
          JSON.stringify(locator.classes),
          true,
          'Class',
          modifierStr,
          !!isNot,
        );
  return {
    pass: res.pass,
    message: () => res.message,
  };
}
