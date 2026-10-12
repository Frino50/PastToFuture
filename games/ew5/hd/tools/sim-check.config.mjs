// Construit tools/sim-check.ts pour Node (pnpm check:sim).
import { defineConfig } from 'vite';

export default defineConfig({
  root: import.meta.dirname,
  logLevel: 'warn',
  build: {
    ssr: 'sim-check.ts', outDir: 'dist', emptyOutDir: true, target: 'node22', minify: false,
    rollupOptions: { output: { entryFileNames: 'sim-check.mjs' } },
  },
  ssr: { noExternal: true },
});
