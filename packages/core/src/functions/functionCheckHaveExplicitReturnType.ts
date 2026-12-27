import { nativeFunctionCheckHaveExplicitReturnType } from '@archest/core-rust';
import type { RuleResult } from '../types';
import type { FunctionLocatorData } from './types';

export function functionCheckHaveExplicitReturnType(
  locator: FunctionLocatorData,
  isNot: boolean,
): RuleResult {
  const res =
    locator.archestProject && locator._itemRefs
      ? locator.archestProject.checkFunctionsExplicitReturnType(
          locator._itemRefs,
          !!isNot,
        )
      : nativeFunctionCheckHaveExplicitReturnType(
          JSON.stringify(locator.functions),
          !!isNot,
        );
  return {
    pass: res.pass,
    message: () => res.message,
  };
}
