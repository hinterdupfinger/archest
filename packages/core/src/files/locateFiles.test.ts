import { describe, expect, it } from 'vitest';
import { createMockProgram, createSourceFile } from '../testUtils';
import { locateFiles } from './locateFiles';

describe('locateFiles', () => {
  it('should filter files by inFolder query', () => {
    const file1 = createSourceFile('function a() {}', 'src/domain/file1.ts');
    const file2 = createSourceFile('function b() {}', 'src/infra/file2.ts');
    const project = createMockProgram([file1, file2]);
    const result = locateFiles(project.files, project, undefined, {
      inFolder: 'domain',
    });
    expect(result.files.length).toBe(1);
    expect(result.files[0].path).toBe('src/domain/file1.ts');
  });

  it('should filter files by matchNamePattern query', () => {
    const file1 = createSourceFile('function a() {}', 'src/domain/file1.ts');
    const file2 = createSourceFile(
      'function b() {}',
      'src/domain/file2.spec.ts',
    );
    const project = createMockProgram([file1, file2]);
    const result = locateFiles(project.files, project, undefined, {
      matchNamePattern: /\.spec\.ts$/,
    });
    expect(result.files.length).toBe(1);
    expect(result.files[0].path).toBe('src/domain/file2.spec.ts');
  });

  it('should filter files by withClass and withFunction queries', () => {
    const file1 = createSourceFile(
      'export class OrderService {}',
      'src/domain/OrderService.ts',
    );
    const file2 = createSourceFile(
      'export function formatPrice() {}',
      'src/utils/formatPrice.ts',
    );
    const project = createMockProgram([file1, file2]);

    const classFiles = locateFiles(project.files, project, undefined, {
      withClass: { matchNamePattern: /Service$/ },
    });
    expect(classFiles.files.map((item) => item.path)).toEqual([
      'src/domain/OrderService.ts',
    ]);

    const fnFiles = locateFiles(project.files, project, undefined, {
      withFunction: { matchNamePattern: /^format/ },
    });
    expect(fnFiles.files.map((item) => item.path)).toEqual([
      'src/utils/formatPrice.ts',
    ]);
  });
});
