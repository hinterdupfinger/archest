import { nativeFunctionCheckHaveNameMatchingFileName } from '@archest/core-rust';
import type { RuleResult } from '../types';
import type { FunctionLocatorData } from './types';

export function functionCheckHaveNameMatchingFileName(
  locator: FunctionLocatorData,
  isNot: boolean,
): RuleResult {
  const res =
    locator.archestProject && locator._itemRefs
      ? locator.archestProject.checkFunctionsNameMatchingFile(
          locator._itemRefs,
          !!isNot,
        )
      : nativeFunctionCheckHaveNameMatchingFileName(
          JSON.stringify(locator.functions),
          !!isNot,
        );
  return {
    pass: res.pass,
    message: () => res.message,
  };
}
