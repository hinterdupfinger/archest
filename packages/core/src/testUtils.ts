import { ArchestProject } from '@archest/core-rust';

import type {
  ClassData,
  FileData,
  FunctionData,
  ProjectData,
  PropertyData,
  TypeData,
} from './dto';

export interface MockSourceFile {
  fileName: string;
  fileData: FileData;
}

export function createSourceFile(
  code: string,
  fileName = 'test.ts',
): MockSourceFile {
  const project = ArchestProject.fromSources([
    { path: fileName, content: code },
  ]);
  const parsed: ProjectData = JSON.parse(project.projectData());
  const fileData: FileData = parsed.files[0] ?? {
    path: fileName,
    classes: [],
    types: [],
    functions: [],
    properties: [],
    dependencies: [],
    external_dependencies: [],
  };
  return {
    fileName,
    fileData,
  };
}

export function createMockProgram(sourceFiles: MockSourceFile[]): ProjectData {
  return {
    files: sourceFiles.map((sf) => sf.fileData),
  };
}

export function createMockArchestProject(
  projectData: ProjectData,
): ArchestProject {
  return ArchestProject.parseMock(JSON.stringify(projectData));
}

export function getClasses(
  sourceFile: MockSourceFile,
): (ClassData & { _filePath: string })[] {
  return (sourceFile.fileData.classes || []).map((cls) => ({
    ...cls,
    _filePath: sourceFile.fileName,
  }));
}

export function getTypes(
  sourceFile: MockSourceFile,
): (TypeData & { _filePath: string })[] {
  return (sourceFile.fileData.types || []).map((ty) => ({
    ...ty,
    _filePath: sourceFile.fileName,
  }));
}

export function getFunctions(
  sourceFile: MockSourceFile,
): (FunctionData & { _filePath: string })[] {
  return (sourceFile.fileData.functions || []).map((fn) => ({
    ...fn,
    _filePath: sourceFile.fileName,
  }));
}

export function getProperties(
  sourceFile: MockSourceFile,
): (PropertyData & { _filePath: string })[] {
  return (sourceFile.fileData.properties || []).map((prop) => ({
    ...prop,
    _filePath: sourceFile.fileName,
  }));
}
