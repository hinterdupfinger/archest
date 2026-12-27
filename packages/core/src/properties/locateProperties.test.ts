import { describe, expect, it } from 'vitest';
import { createSourceFile, getProperties } from '../testUtils';
import { locateProperties } from './locateProperties';

describe('locateProperties', () => {
  it('should return all properties if no query options', () => {
    const file1 = createSourceFile('class A { prop: string; }');
    const properties = getProperties(file1);
    // biome-ignore lint/suspicious/noExplicitAny: Mocking projectData for tests
    const result = locateProperties(properties, {} as any);
    expect(result.properties.length).toBe(1);
  });
});
