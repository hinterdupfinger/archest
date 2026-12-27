[**@archest/vitest**](../README.md)

***

[@archest/vitest](../README.md) / PropertyQueryOptions

# Interface: PropertyQueryOptions

Defined in: core/dist/properties/types.d.ts:15

Options to filter class properties or interface members when querying the AST via `getProperties()`.

## Properties

### inFolder?

> `optional` **inFolder?**: `string`

Defined in: core/dist/properties/types.d.ts:17

Filters properties to only include those residing in a specific folder path.

***

### matchNamePattern?

> `optional` **matchNamePattern?**: `string` \| `RegExp`

Defined in: core/dist/properties/types.d.ts:19

Filters properties by a string or RegExp matching their name.
