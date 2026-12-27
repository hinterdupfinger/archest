[**@archest/vitest**](../README.md)

***

[@archest/vitest](../README.md) / TypeQueryOptions

# Interface: TypeQueryOptions

Defined in: core/dist/declarations/types.d.ts:15

Options to filter language-independent type declarations (`class`, `interface`, `struct`, `trait`, `enum`, `record`, `object`, `typeAlias`) via `getTypes()`.

## Properties

### extending?

> `optional` **extending?**: `string`

Defined in: core/dist/declarations/types.d.ts:25

Filters types to only include those extending the specified base type.

***

### havingModifier?

> `optional` **havingModifier?**: `string`

Defined in: core/dist/declarations/types.d.ts:29

Filters types to only include those with the specified modifier (e.g., 'export', 'public', 'abstract').

***

### implementing?

> `optional` **implementing?**: `string`

Defined in: core/dist/declarations/types.d.ts:27

Filters types to only include those implementing the specified interface or trait.

***

### inFolder?

> `optional` **inFolder?**: `string`

Defined in: core/dist/declarations/types.d.ts:19

Filters types to only include those residing in a specific folder path.

***

### kind?

> `optional` **kind?**: `string`

Defined in: core/dist/declarations/types.d.ts:17

Filters declarations by normalized type kind (e.g., 'class', 'interface', 'enum', 'struct', 'trait', 'typeAlias').

***

### matchNamePattern?

> `optional` **matchNamePattern?**: `string` \| `RegExp`

Defined in: core/dist/declarations/types.d.ts:21

Filters types by a string or RegExp matching their name.

***

### withDecorator?

> `optional` **withDecorator?**: `string`

Defined in: core/dist/declarations/types.d.ts:23

Filters types to only include those with the specified decorator/annotation/attribute applied.
