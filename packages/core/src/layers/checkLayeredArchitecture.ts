import type { RuleResult } from '../types';
import type { LayeredArchitectureData } from './types';

export function checkLayeredArchitecture(
  data: LayeredArchitectureData,
): RuleResult {
  if (
    data.archestProject &&
    data._constraints &&
    data._constraints.length === data.assertions.length
  ) {
    const layers = Array.from(data.layers.entries()).map(
      ([name, folderPattern]) => ({
        name,
        folderPattern,
      }),
    );
    const res = data.archestProject.checkLayeredArchitecture(
      JSON.stringify({
        layers,
        constraints: data._constraints,
      }),
    );
    return {
      pass: res.pass,
      message: () => res.message,
    };
  }

  const violations: string[] = [];
  for (const assertion of data.assertions) {
    violations.push(...assertion(data.files));
  }
  return {
    pass: violations.length === 0,
    message: () => violations.join('\n'),
  };
}
