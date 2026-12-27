[**@archest/vitest**](../README.md)

***

[@archest/vitest](../README.md) / FunctionData

# Interface: FunctionData

Defined in: core/dist/dto.d.ts:97

Represents a function declaration, method, or arrow function extracted from a file.

## Properties

### cyclomatic\_complexity?

> `optional` **cyclomatic\_complexity?**: `number`

Defined in: core/dist/dto.d.ts:109

The computed McCabe cyclomatic complexity of the function body.

***

### has\_explicit\_return\_type

> **has\_explicit\_return\_type**: `boolean`

Defined in: core/dist/dto.d.ts:107

True if the function explicitly declares a return type.

***

### is\_async

> **is\_async**: `boolean`

Defined in: core/dist/dto.d.ts:103

True if the function is marked as async / suspend.

***

### is\_exported

> **is\_exported**: `boolean`

Defined in: core/dist/dto.d.ts:101

True if the function is exported from the file.

***

### is\_top\_level

> **is\_top\_level**: `boolean`

Defined in: core/dist/dto.d.ts:105

True if the function is defined at the root level of the file context.

***

### maintainability\_index?

> `optional` **maintainability\_index?**: `number`

Defined in: core/dist/dto.d.ts:111

The computed Halstead maintainability index (0-100).

***

### name

> **name**: `string` \| `null`

Defined in: core/dist/dto.d.ts:99

The name of the function, or null if anonymous.
