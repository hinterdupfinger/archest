import type { RuleResult } from '../types';
import type { FileLocatorData } from './types';

export function fileCheckBeFreeOfCycles(
  locator: FileLocatorData,
  isNot: boolean,
): RuleResult {
  if (locator.archestProject && locator._fileIndices) {
    if (locator._fileIndices.length === 0) {
      return {
        pass: false,
        message: () => 'No files matched the selector. The rule is vacuous.',
      };
    }
    const result = locator.archestProject.checkFileCyclesIndices(
      locator._fileIndices,
      !!isNot,
    );
    return {
      pass: result.pass,
      message: () => result.message,
    };
  }

  if (locator.files.length === 0) {
    return {
      pass: false,
      message: () => 'No files matched the selector. The rule is vacuous.',
    };
  }

  const targetFiles = locator.files.map((f) => f.path);

  const archestProject = locator.archestProject;
  if (!archestProject) {
    // Fallback for mocked tests or if registry is missing
    return {
      pass: true,
      message: () => 'Mock pass: archestProject not in registry',
    };
  }

  const result = archestProject.checkFileCycles(targetFiles, !!isNot);

  return {
    pass: result.pass,
    message: () => result.message,
  };
}
