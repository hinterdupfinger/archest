import { nativeTypeCheckMatchNamePattern } from '@archest/core-rust';
import type { RuleResult } from '../types';
import { serializePattern } from '../utils/serializePattern';
import type { TypeLocatorData } from './types';

export function typeCheckMatchNamePattern(
  locator: TypeLocatorData,
  pattern: string | RegExp,
  isNot: boolean,
): RuleResult {
  const { source, display } = serializePattern(pattern);
  const res =
    locator.archestProject && locator._itemRefs
      ? locator.archestProject.checkTypesMatchName(
          locator._itemRefs,
          'Type',
          source,
          display,
          !!isNot,
        )
      : nativeTypeCheckMatchNamePattern(
          JSON.stringify(locator.types),
          false,
          'Type',
          source,
          display,
          !!isNot,
        );
  return {
    pass: res.pass,
    message: () => res.message,
  };
}
