import { nativeFunctionCheckHaveMinMaintainabilityIndex } from '@archest/core-rust';
import type { RuleResult } from '../types';
import type { FunctionLocatorData } from './types';

export function functionCheckHaveMinMaintainabilityIndex(
  locator: FunctionLocatorData,
  min: number,
  isNot: boolean,
): RuleResult {
  const res =
    locator.archestProject && locator._itemRefs
      ? locator.archestProject.checkFunctionsMinMi(
          locator._itemRefs,
          min,
          !!isNot,
        )
      : nativeFunctionCheckHaveMinMaintainabilityIndex(
          JSON.stringify(locator.functions),
          min,
          !!isNot,
        );
  return {
    pass: res.pass,
    message: () => res.message,
  };
}
