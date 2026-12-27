import type { ArchestProject, NapiItemRef } from '@archest/core-rust';
import type { ProjectData, TypeData, TypeKind } from '../dto';

export interface TypeLocatorData {
  type: 'TypeLocator';
  types: (TypeData & { _filePath: string })[];
  projectData: ProjectData;
  archestProject?: ArchestProject;
  _itemRefs?: NapiItemRef[];
}

/**
 * Options to filter language-independent type declarations (`class`, `interface`, `struct`, `trait`, `enum`, `record`, `object`, `typeAlias`) via `getTypes()`.
 */
export interface TypeQueryOptions {
  /** Filters declarations by normalized type kind (e.g., 'class', 'interface', 'enum', 'struct', 'trait', 'typeAlias'). */
  kind?: TypeKind | string;
  /** Filters types to only include those residing in a specific folder path. */
  inFolder?: string;
  /** Filters types by a string or RegExp matching their name. */
  matchNamePattern?: string | RegExp;
  /** Filters types to only include those with the specified decorator/annotation/attribute applied. */
  withDecorator?: string;
  /** Filters types to only include those extending the specified base type. */
  extending?: string;
  /** Filters types to only include those implementing the specified interface or trait. */
  implementing?: string;
  /** Filters types to only include those with the specified modifier (e.g., 'export', 'public', 'abstract'). */
  havingModifier?: string;
}
