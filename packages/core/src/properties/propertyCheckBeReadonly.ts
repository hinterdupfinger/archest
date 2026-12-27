import { nativePropertyCheckBeReadonly } from '@archest/core-rust';
import type { RuleResult } from '../types';
import type { PropertyLocatorData } from './types';

export function propertyCheckBeReadonly(
  locator: PropertyLocatorData,
  isNot: boolean,
): RuleResult {
  const res =
    locator.archestProject && locator._itemRefs
      ? locator.archestProject.checkPropertiesBeReadonly(
          locator._itemRefs,
          !!isNot,
        )
      : nativePropertyCheckBeReadonly(
          JSON.stringify(locator.properties),
          !!isNot,
        );
  return {
    pass: res.pass,
    message: () => res.message,
  };
}
