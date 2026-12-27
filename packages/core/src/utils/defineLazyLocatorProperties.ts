export function defineLazyLocatorProperties<T extends object>(
  target: T,
  hiddenProps: Record<string, unknown>,
  lazyEnumerableGetters: Record<string, () => unknown>,
): T {
  for (const [key, value] of Object.entries(hiddenProps)) {
    if (value !== undefined) {
      Object.defineProperty(target, key, {
        value,
        enumerable: false,
        writable: true,
        configurable: true,
      });
    }
  }

  for (const [key, compute] of Object.entries(lazyEnumerableGetters)) {
    let cached: unknown;
    let computed = false;
    Object.defineProperty(target, key, {
      enumerable: true,
      configurable: true,
      get() {
        if (!computed) {
          cached = compute();
          computed = true;
        }
        return cached;
      },
      set(newValue: unknown) {
        cached = newValue;
        computed = true;
        Reflect.set(target, '_fileIndices', undefined);
        Reflect.set(target, '_itemRefs', undefined);
      },
    });
  }

  return target;
}
