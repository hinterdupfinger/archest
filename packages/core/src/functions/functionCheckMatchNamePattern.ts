import { nativeFunctionCheckMatchNamePattern } from '@archest/core-rust';
import type { RuleResult } from '../types';
import { serializePattern } from '../utils/serializePattern';
import type { FunctionLocatorData } from './types';

export function functionCheckMatchNamePattern(
  locator: FunctionLocatorData,
  pattern: string | RegExp,
  isNot: boolean,
): RuleResult {
  const { source, display } = serializePattern(pattern);
  const res =
    locator.archestProject && locator._itemRefs
      ? locator.archestProject.checkFunctionsMatchName(
          locator._itemRefs,
          source,
          display,
          !!isNot,
        )
      : nativeFunctionCheckMatchNamePattern(
          JSON.stringify(locator.functions),
          source,
          display,
          !!isNot,
        );
  return {
    pass: res.pass,
    message: () => res.message,
  };
}
