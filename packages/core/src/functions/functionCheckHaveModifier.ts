import { nativeFunctionCheckHaveModifier } from '@archest/core-rust';
import type { RuleResult } from '../types';
import type { FunctionLocatorData } from './types';

export function functionCheckHaveModifier(
  locator: FunctionLocatorData,
  modifierStr: string,
  isNot: boolean,
): RuleResult {
  const res =
    locator.archestProject && locator._itemRefs
      ? locator.archestProject.checkFunctionsHaveModifier(
          locator._itemRefs,
          modifierStr,
          !!isNot,
        )
      : nativeFunctionCheckHaveModifier(
          JSON.stringify(locator.functions),
          modifierStr,
          !!isNot,
        );
  return {
    pass: res.pass,
    message: () => res.message,
  };
}
