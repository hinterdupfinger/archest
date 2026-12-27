import { describe, expect, it } from 'vitest';
import { createSourceFile, getTypes } from '../testUtils';
import { locateTypes } from './locateTypes';

describe('locateTypes', () => {
  it('locates classes, interfaces, enums, and type aliases and filters by kind', () => {
    const sf = createSourceFile(
      `
      export interface UserPort {}
      export enum UserRole { Admin, Guest }
      export type UserId = string;
      export class UserService implements UserPort {}
    `,
      'src/domain/UserService.ts',
    );
    const allTypes = getTypes(sf);
    expect(allTypes.length).toBe(4);

    // biome-ignore lint/suspicious/noExplicitAny: Mock projectData for unit test
    const interfaces = locateTypes(allTypes, {} as any, { kind: 'interface' });
    expect(interfaces.types.map((t) => t.name)).toEqual(['UserPort']);

    // biome-ignore lint/suspicious/noExplicitAny: Mock projectData for unit test
    const enums = locateTypes(allTypes, {} as any, { kind: 'enum' });
    expect(enums.types.map((t) => t.name)).toEqual(['UserRole']);
  });
});
