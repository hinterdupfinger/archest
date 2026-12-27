import { ArchestProject } from '@archest/core-rust';
import type { RuleResult } from '../types';
import type { SliceLocatorData } from './types';

export function sliceCheckBeFreeOfCycles(
  locator: SliceLocatorData,
  isNot: boolean,
): RuleResult {
  if (locator.sliceIds.size === 0) {
    return {
      pass: false,
      message: () => 'No slices matched the selector. The rule is vacuous.',
    };
  }

  if (locator.archestProject && locator.rawPattern) {
    const res = locator.archestProject.checkSliceCycles(
      locator.rawPattern,
      !!isNot,
    );
    return {
      pass: res.pass,
      message: () => res.message,
    };
  }

  const allFiles = Array.from(locator.sliceFiles.values()).flat();
  const mockProject = ArchestProject.parseMock(
    JSON.stringify({ files: allFiles }),
  );
  const pattern = locator.rawPattern || '*';
  const res = mockProject.checkSliceCycles(pattern, !!isNot);
  return {
    pass: res.pass,
    message: () => res.message,
  };
}
