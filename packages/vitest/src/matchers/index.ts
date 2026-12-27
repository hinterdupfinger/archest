import { createMatchers } from '@archest/core';
import { expect } from 'vitest';

export * from './models';

/**
 * Registers all Archest custom matchers (e.g., `toResideInFolder`, `toHaveModifier`)
 * with Vitest's `expect` instance.
 *
 * Call this function once before running architectural tests (typically in a Vitest setup file).
 *
 * @example
 * ```typescript
 * // test/setup.ts
 * import { setupMatchers } from '@archest/vitest';
 * setupMatchers();
 * ```
 */
export function setupMatchers(): void {
  expect.extend(createMatchers());
}
