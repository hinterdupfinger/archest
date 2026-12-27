import { resolve } from 'node:path';
import { defineConfig } from 'vitest/config';

export default defineConfig({
  build: {
    lib: {
      entry: resolve(__dirname, 'src/index.ts'),
      name: 'VitestArch',
      fileName: (format) => `index.${format === 'es' ? 'mjs' : 'js'}`,
    },
    rollupOptions: {
      external: [
        'vitest',
        'path',
        'fs',
        'node:path',
        'node:fs',
        '@archest/core-rust',
      ],
    },
    sourcemap: true,
  },
  test: {
    server: {
      deps: {
        external: [/@archest\/core-rust/],
      },
    },
  },
});
