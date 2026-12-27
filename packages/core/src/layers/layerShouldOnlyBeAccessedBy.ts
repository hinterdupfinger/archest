import { nativeCheckLayeredArchitectureOnFiles } from '@archest/core-rust';
import type { LayeredArchitectureData } from './types';

export function layerShouldOnlyBeAccessedBy(
  data: LayeredArchitectureData,
  targetLayer: string,
  allowedLayers: string[],
): LayeredArchitectureData {
  if (!data.layers.has(targetLayer)) {
    throw new Error(`Layer ${targetLayer} is not defined`);
  }

  const constraint = {
    kind: 'onlyAccessedBy' as const,
    target_layer: targetLayer,
    allowed_layers: allowedLayers,
  };
  data._constraints?.push(constraint);

  data.assertions.push((files) => {
    const layers = Array.from(data.layers.entries()).map(
      ([name, folderPattern]) => ({
        name,
        folderPattern,
      }),
    );
    const spec = {
      layers,
      constraints: [constraint],
    };
    const res = nativeCheckLayeredArchitectureOnFiles(
      JSON.stringify(files),
      JSON.stringify(spec),
    );
    return res.pass || !res.message ? [] : res.message.split('\n');
  });

  return data;
}
