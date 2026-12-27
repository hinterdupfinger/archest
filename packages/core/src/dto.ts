/**
 * Language-independent kind of a declared type in the analyzed codebase.
 */
export type TypeKind =
  | 'class'
  | 'interface'
  | 'trait'
  | 'struct'
  | 'enum'
  | 'record'
  | 'object'
  | 'typeAlias';

/**
 * Represents the entire parsed project structure containing all analyzed files.
 * This is the root node returned by the native Rust parser.
 */
export interface ProjectData {
  /** A list of all files that were successfully parsed in the project workspace. */
  files: FileData[];
  /** The root directory of the parsed project. */
  projectRoot?: string;
}

/**
 * Represents a single source file in the project.
 * Contains information about its path, dependencies, and all nested code blocks.
 */
export interface FileData {
  /** The absolute path to the file. */
  path: string;
  /** An array of all classes defined within this file. */
  classes: ClassData[];
  /** An array of all language-independent type declarations (classes, interfaces, structs, traits, enums, etc.) defined within this file. */
  types?: TypeData[];
  /** An array of all top-level or exported functions defined within this file. */
  functions: FunctionData[];
  /** An array of properties extracted from classes or objects in the file. */
  properties: PropertyData[];
  /** An array of resolved internal module paths this file imports. */
  dependencies?: string[];
  /** An array of external module imports (e.g., 'react', 'lodash'). */
  external_dependencies?: string[];
  /** An array of type-only module paths this file imports. */
  type_dependencies?: string[];
  /** An array of external type-only module imports. */
  external_type_dependencies?: string[];
  /** Optional logical namespace or package name (e.g. JVM/Go package). */
  package_name?: string | null;
}

/**
 * Represents a language-neutral type declaration (class, interface, struct, trait, enum, record, object, or typeAlias).
 */
export interface TypeData {
  /** The name of the type, or null if anonymous. */
  name: string | null;
  /** The normalized kind of type declaration (e.g., 'class', 'interface', 'enum', 'struct', 'trait'). */
  kind: TypeKind | string;
  /** True if the type is exported/publicly visible from its module. */
  is_exported: boolean;
  /** True if the type has a default export modifier. */
  is_default: boolean;
  /** True if the type is abstract (or an interface/trait). */
  is_abstract: boolean;
  /** True if the type is declared at the top level of the file rather than nested inside another type. */
  is_top_level?: boolean;
  /** Primary base type extended by this declaration, if any. */
  extends: string | null;
  /** All supertypes extended by this declaration (supports multiple inheritance / interface extension). */
  supertypes?: string[];
  /** Interfaces or traits implemented by this declaration. */
  implements: string[];
  /** Decorators, annotations, or attributes applied to the declaration. */
  decorators: string[];
  /** The computed McCabe cyclomatic complexity of the type. */
  cyclomatic_complexity?: number;
  /** The computed Halstead maintainability index (0-100). */
  maintainability_index?: number;
}

/**
 * Represents a class declaration extracted from a source file.
 * Includes architectural metadata such as its hierarchy and complexity.
 */
export interface ClassData {
  /** The name of the class, or null if it is an anonymous class. */
  name: string | null;
  /** True if the class has an 'export' modifier. */
  is_exported: boolean;
  /** True if the class has an 'export default' modifier. */
  is_default: boolean;
  /** True if the class is marked as abstract. */
  is_abstract: boolean;
  /** The name of the parent class it extends, if any. */
  extends: string | null;
  /** An array of interface names this class implements. */
  implements: string[];
  /** An array of decorator names applied to the class. */
  decorators: string[];
  /** The computed McCabe cyclomatic complexity of the class methods. */
  cyclomatic_complexity?: number;
  /** The computed Halstead maintainability index (0-100). */
  maintainability_index?: number;
}

/**
 * Represents a function declaration, method, or arrow function extracted from a file.
 */
export interface FunctionData {
  /** The name of the function, or null if anonymous. */
  name: string | null;
  /** True if the function is exported from the file. */
  is_exported: boolean;
  /** True if the function is marked as async / suspend. */
  is_async: boolean;
  /** True if the function is defined at the root level of the file context. */
  is_top_level: boolean;
  /** True if the function explicitly declares a return type. */
  has_explicit_return_type: boolean;
  /** The computed McCabe cyclomatic complexity of the function body. */
  cyclomatic_complexity?: number;
  /** The computed Halstead maintainability index (0-100). */
  maintainability_index?: number;
}

/**
 * Represents a class property, struct field, or interface member extracted from the AST.
 */
export interface PropertyData {
  /** The name of the property. */
  name: string;
  /** True if the property is marked as readonly / immutable. */
  is_readonly: boolean;
}
