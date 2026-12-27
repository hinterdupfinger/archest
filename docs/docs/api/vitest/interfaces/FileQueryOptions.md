[**@archest/vitest**](../README.md)

***

[@archest/vitest](../README.md) / FileQueryOptions

# Interface: FileQueryOptions

Defined in: core/dist/files/types.d.ts:16

Options to filter files when querying the AST via `getFiles()`.

## Properties

### inFolder?

> `optional` **inFolder?**: `string`

Defined in: core/dist/files/types.d.ts:18

Filters files to only include those residing in a specific folder path.

***

### matchNamePattern?

> `optional` **matchNamePattern?**: `string` \| `RegExp`

Defined in: core/dist/files/types.d.ts:20

Filters files by a string or RegExp matching their file path.

***

### withClass?

> `optional` **withClass?**: [`ClassQueryOptions`](ClassQueryOptions.md)

Defined in: core/dist/files/types.d.ts:24

Filters files to only include those containing a class matching the criteria.

***

### withFunction?

> `optional` **withFunction?**: [`FunctionQueryOptions`](FunctionQueryOptions.md)

Defined in: core/dist/files/types.d.ts:22

Filters files to only include those containing a function matching the criteria.

***

### withType?

> `optional` **withType?**: [`TypeQueryOptions`](TypeQueryOptions.md)

Defined in: core/dist/files/types.d.ts:26

Filters files to only include those containing a type declaration matching the criteria.
