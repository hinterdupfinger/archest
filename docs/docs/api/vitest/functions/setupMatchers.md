[**@archest/vitest**](../README.md)

***

[@archest/vitest](../README.md) / setupMatchers

# Function: setupMatchers()

> **setupMatchers**(): `void`

Defined in: [vitest/src/matchers/index.ts:19](https://github.com/hinterdupfinger/archest/blob/7be35e9dd3c2ac55286ddf0c8e66cb3bf6c17414/packages/vitest/src/matchers/index.ts#L19)

Registers all Archest custom matchers (e.g., `toResideInFolder`, `toHaveModifier`)
with Vitest's `expect` instance.

Call this function once before running architectural tests (typically in a Vitest setup file).

## Returns

`void`

## Example

```typescript
// test/setup.ts
import { setupMatchers } from '@archest/vitest';
setupMatchers();
```
