/// <reference types="jest" />
import { createMatchers } from '@archest/core';

export * from './models';

/**
 * Registers all Archest custom matchers (e.g., `toResideInFolder`, `toHaveModifier`)
 * with Jest's global `expect` instance.
 *
 * Call this function once before running architectural tests (typically via `setupFilesAfterEnv`).
 *
 * @example
 * ```typescript
 * // test/setup.ts
 * import { setupMatchers } from '@archest/jest';
 * setupMatchers();
 * ```
 */
export function setupMatchers(): void {
  expect.extend(createMatchers());
}
