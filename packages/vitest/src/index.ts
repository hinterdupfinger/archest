// 1. Core API

// 3. Locator Query Options
// 4. Shared DTOs
export type {
  ClassData,
  ClassQueryOptions,
  FileData,
  FileQueryOptions,
  FunctionData,
  FunctionQueryOptions,
  ProjectData,
  PropertyData,
  PropertyQueryOptions,
  TypeData,
  TypeKind,
  TypeQueryOptions,
} from '@archest/core';
export {
  type ParseProjectOptions,
  parseProject,
} from '@archest/core';
// 2. Vitest Integrations
export { type ArchestMatchers, setupMatchers } from './matchers';

import type { ArchestMatchers } from './matchers';

declare global {
  namespace Chai {
    interface Assertion extends ArchestMatchers {}
  }
}

declare module 'vitest' {
  // biome-ignore lint/suspicious/noExplicitAny: Matcher signature
  interface AsymmetricMatchersContaining extends ArchestMatchers<any> {}
}
