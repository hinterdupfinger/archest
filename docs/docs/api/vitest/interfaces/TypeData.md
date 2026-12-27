[**@archest/vitest**](../README.md)

***

[@archest/vitest](../README.md) / TypeData

# Interface: TypeData

Defined in: core/dist/dto.d.ts:44

Represents a language-neutral type declaration (class, interface, struct, trait, enum, record, object, or typeAlias).

## Properties

### cyclomatic\_complexity?

> `optional` **cyclomatic\_complexity?**: `number`

Defined in: core/dist/dto.d.ts:66

The computed McCabe cyclomatic complexity of the type.

***

### decorators

> **decorators**: `string`[]

Defined in: core/dist/dto.d.ts:64

Decorators, annotations, or attributes applied to the declaration.

***

### extends

> **extends**: `string` \| `null`

Defined in: core/dist/dto.d.ts:58

Primary base type extended by this declaration, if any.

***

### implements

> **implements**: `string`[]

Defined in: core/dist/dto.d.ts:62

Interfaces or traits implemented by this declaration.

***

### is\_abstract

> **is\_abstract**: `boolean`

Defined in: core/dist/dto.d.ts:54

True if the type is abstract (or an interface/trait).

***

### is\_default

> **is\_default**: `boolean`

Defined in: core/dist/dto.d.ts:52

True if the type has a default export modifier.

***

### is\_exported

> **is\_exported**: `boolean`

Defined in: core/dist/dto.d.ts:50

True if the type is exported/publicly visible from its module.

***

### is\_top\_level?

> `optional` **is\_top\_level?**: `boolean`

Defined in: core/dist/dto.d.ts:56

True if the type is declared at the top level of the file rather than nested inside another type.

***

### kind

> **kind**: `string`

Defined in: core/dist/dto.d.ts:48

The normalized kind of type declaration (e.g., 'class', 'interface', 'enum', 'struct', 'trait').

***

### maintainability\_index?

> `optional` **maintainability\_index?**: `number`

Defined in: core/dist/dto.d.ts:68

The computed Halstead maintainability index (0-100).

***

### name

> **name**: `string` \| `null`

Defined in: core/dist/dto.d.ts:46

The name of the type, or null if anonymous.

***

### supertypes?

> `optional` **supertypes?**: `string`[]

Defined in: core/dist/dto.d.ts:60

All supertypes extended by this declaration (supports multiple inheritance / interface extension).
