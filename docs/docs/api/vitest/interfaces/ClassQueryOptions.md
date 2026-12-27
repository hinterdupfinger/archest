[**@archest/vitest**](../README.md)

***

[@archest/vitest](../README.md) / ClassQueryOptions

# Interface: ClassQueryOptions

Defined in: core/dist/classes/types.d.ts:15

Options to filter classes when querying the AST via `getClasses()`.

## Properties

### extending?

> `optional` **extending?**: `string`

Defined in: core/dist/classes/types.d.ts:23

Filters classes to only include those extending the specified base class.

***

### havingModifier?

> `optional` **havingModifier?**: `string`

Defined in: core/dist/classes/types.d.ts:27

Filters classes to only include those with the specified AST modifier (e.g., 'export', 'abstract').

***

### implementing?

> `optional` **implementing?**: `string`

Defined in: core/dist/classes/types.d.ts:25

Filters classes to only include those implementing the specified interface.

***

### inFolder?

> `optional` **inFolder?**: `string`

Defined in: core/dist/classes/types.d.ts:17

Filters classes to only include those residing in a specific folder path.

***

### matchNamePattern?

> `optional` **matchNamePattern?**: `string` \| `RegExp`

Defined in: core/dist/classes/types.d.ts:19

Filters classes by a string or RegExp matching their name.

***

### withDecorator?

> `optional` **withDecorator?**: `string`

Defined in: core/dist/classes/types.d.ts:21

Filters classes to only include those that have the specified decorator applied.
