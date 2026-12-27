import { ArchestProject } from '@archest/core-rust';
import type { RuleResult } from '../types';
import type { SliceLocatorData } from './types';

export function sliceCheckHaveMaxDistanceFromMainSequence(
  locator: SliceLocatorData,
  max: number,
  isNot: boolean,
): RuleResult {
  if (locator.sliceIds.size === 0) {
    return {
      pass: false,
      message: () => 'No slices matched the selector. The rule is vacuous.',
    };
  }

  if (locator.archestProject && locator.rawPattern) {
    const res = locator.archestProject.checkSliceMaxDistance(
      locator.rawPattern,
      max,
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
  const res = mockProject.checkSliceMaxDistance(pattern, max, !!isNot);
  return {
    pass: res.pass,
    message: () => res.message,
  };
}
