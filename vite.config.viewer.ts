import { defineConfig } from 'vite';
import vue from '@vitejs/plugin-vue';
// @ts-expect-error type error without @types/node package
import path from 'node:path';
// @ts-expect-error type error without @types/node package
import { fileURLToPath } from 'node:url';

const rootDir = path.dirname(fileURLToPath(import.meta.url));

export default defineConfig({
  root: path.resolve(rootDir, 'viewer'),
  publicDir: path.resolve(rootDir, 'viewer/public'),
  base: './',
  plugins: [vue()],
  resolve: {
    alias: {
      '/src': path.resolve(rootDir, 'src'),
    },
  },
  build: {
    outDir: path.resolve(rootDir, 'dist-viewer'),
    emptyOutDir: true,
    assetsDir: 'assets',
  },
});
