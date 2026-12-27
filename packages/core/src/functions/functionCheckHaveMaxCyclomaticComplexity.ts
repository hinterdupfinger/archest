import { nativeFunctionCheckHaveMaxCyclomaticComplexity } from '@archest/core-rust';
import type { RuleResult } from '../types';
import type { FunctionLocatorData } from './types';

export function functionCheckHaveMaxCyclomaticComplexity(
  locator: FunctionLocatorData,
  max: number,
  isNot: boolean,
): RuleResult {
  const res =
    locator.archestProject && locator._itemRefs
      ? locator.archestProject.checkFunctionsMaxComplexity(
          locator._itemRefs,
          max,
          !!isNot,
        )
      : nativeFunctionCheckHaveMaxCyclomaticComplexity(
          JSON.stringify(locator.functions),
          max,
          !!isNot,
        );
  return {
    pass: res.pass,
    message: () => res.message,
  };
}
