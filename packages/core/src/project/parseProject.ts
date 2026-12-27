import { ArchestProject } from '@archest/core-rust';
import { locateClasses } from '../classes/locateClasses';
import type { ClassQueryOptions } from '../classes/types';
import { locateTypes } from '../declarations/locateTypes';
import type { TypeQueryOptions } from '../declarations/types';
import type { ProjectData } from '../dto';
import { locateFiles } from '../files/locateFiles';
import type { FileQueryOptions } from '../files/types';
import { locateFunctions } from '../functions/locateFunctions';
import type { FunctionQueryOptions } from '../functions/types';
import { checkLayeredArchitecture } from '../layers/checkLayeredArchitecture';
import { createLayeredArchitecture } from '../layers/createLayeredArchitecture';
import { layer } from '../layers/layer';
import { layerShouldNotBeAccessedByAnyLayer } from '../layers/layerShouldNotBeAccessedByAnyLayer';
import { layerShouldOnlyBeAccessedBy } from '../layers/layerShouldOnlyBeAccessedBy';
import { locateProperties } from '../properties/locateProperties';
import type { PropertyQueryOptions } from '../properties/types';
import { locateSlices } from '../slices/locateSlices';

/**
 * Options to configure how the project is parsed and analyzed.
 */
export interface ParseProjectOptions {
  /**
   * An optional path to a specific tsconfig.json file.
   * If omitted, Archest locates the nearest tsconfig.json from the current working directory.
   */
  tsConfigFilePath?: string;
  /** An array of glob patterns specifying which files to include in the AST parsing. Overrides the tsconfig.json `include` array. */
  include?: string[];
  /** An array of glob patterns specifying which files to exclude from the AST parsing. Overrides the tsconfig.json `exclude` array. */
  exclude?: string[];
}

/**
 * The primary entry point for Archest. Parses a TypeScript or JavaScript project into a searchable
 * Abstract Syntax Tree (AST) using the native Rust engine and native `tsconfig.json` resolution.
 *
 * @param options - Optional configuration for locating the tsconfig and filtering files.
 * @returns A fluent API object containing Locators used to query the project's architecture.
 */
export function parseProject(options: ParseProjectOptions | string = {}) {
  const normalizedOptions: ParseProjectOptions =
    typeof options === 'string' ? { tsConfigFilePath: options } : options;

  const archestProject = ArchestProject.parseTsConfig({
    tsConfigFilePath: normalizedOptions.tsConfigFilePath,
    cwd: process.cwd(),
    include: normalizedOptions.include,
    exclude: normalizedOptions.exclude,
  });

  let cachedProjectData: ProjectData | undefined;
  const getProjectData = (): ProjectData => {
    if (!cachedProjectData) {
      cachedProjectData = JSON.parse(archestProject.projectData());
    }
    return cachedProjectData as ProjectData;
  };

  const emptyProjectData: ProjectData = { files: [] };

  const projectApi = {
    get projectData(): ProjectData {
      return getProjectData();
    },

    getFiles: (queryOptions?: FileQueryOptions) => {
      return locateFiles(
        [],
        emptyProjectData,
        archestProject,
        queryOptions,
        getProjectData,
      );
    },

    getClasses: (queryOptions?: ClassQueryOptions) => {
      return locateClasses(
        [],
        emptyProjectData,
        queryOptions,
        archestProject,
        getProjectData,
      );
    },

    getTypes: (queryOptions?: TypeQueryOptions) => {
      return locateTypes(
        [],
        emptyProjectData,
        queryOptions,
        archestProject,
        getProjectData,
      );
    },

    layeredArchitecture: () => {
      let data = createLayeredArchitecture(
        [],
        emptyProjectData,
        archestProject,
        getProjectData,
      );
      const api = {
        layer: (name: string, folderPattern: string) => {
          data = layer(data, name, folderPattern);
          return api;
        },
        whereLayer: (name: string) => {
          return {
            shouldNotBeAccessedByAnyLayer: () => {
              data = layerShouldNotBeAccessedByAnyLayer(data, name);
              return api;
            },
            shouldOnlyBeAccessedBy: (...allowedLayers: string[]) => {
              data = layerShouldOnlyBeAccessedBy(data, name, allowedLayers);
              return api;
            },
          };
        },
        check: () => checkLayeredArchitecture(data),
        get data() {
          return data;
        },
      };
      return api;
    },

    getFunctions: (queryOptions?: FunctionQueryOptions) => {
      return locateFunctions(
        [],
        emptyProjectData,
        queryOptions,
        archestProject,
        getProjectData,
      );
    },

    getProperties: (queryOptions?: PropertyQueryOptions) => {
      return locateProperties(
        [],
        emptyProjectData,
        queryOptions,
        archestProject,
        getProjectData,
      );
    },

    getSlices: (pattern: string) => {
      return locateSlices(
        [],
        emptyProjectData,
        pattern,
        archestProject,
        getProjectData,
      );
    },
  };

  Object.defineProperty(projectApi, 'archestProject', {
    value: archestProject,
    enumerable: false,
  });

  return projectApi;
}
