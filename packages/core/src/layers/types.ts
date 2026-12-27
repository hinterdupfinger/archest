import type { ArchestProject } from '@archest/core-rust';
import type { FileData, ProjectData } from '../dto';

export type LayerConstraintSpec =
  | {
      kind: 'notAccessedByAny';
      target_layer: string;
    }
  | {
      kind: 'onlyAccessedBy';
      target_layer: string;
      allowed_layers: string[];
    };

export interface LayeredArchitectureData {
  type: 'LayeredArchitecture';
  files: FileData[];
  layers: Map<string, string>;
  assertions: Array<(files: FileData[]) => string[]>;
  projectData: ProjectData;
  archestProject?: ArchestProject;
  _constraints?: LayerConstraintSpec[];
}
