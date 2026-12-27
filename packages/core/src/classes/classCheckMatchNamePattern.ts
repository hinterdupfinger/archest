import { nativeTypeCheckMatchNamePattern } from '@archest/core-rust';
import type { RuleResult } from '../types';
import { serializePattern } from '../utils/serializePattern';
import type { ClassLocatorData } from './types';

export function classCheckMatchNamePattern(
  locator: ClassLocatorData,
  pattern: string | RegExp,
  isNot: boolean,
): RuleResult {
  const { source, display } = serializePattern(pattern);
  const res =
    locator.archestProject && locator._itemRefs
      ? locator.archestProject.checkTypesMatchName(
          locator._itemRefs,
          'Class',
          source,
          display,
          !!isNot,
        )
      : nativeTypeCheckMatchNamePattern(
          JSON.stringify(locator.classes),
          true,
          'Class',
          source,
          display,
          !!isNot,
        );
  return {
    pass: res.pass,
    message: () => res.message,
  };
}
