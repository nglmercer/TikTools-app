import { dirname, resolve } from 'node:path';
import { fileURLToPath } from 'node:url';
import vue from '@vitejs/plugin-vue';
import { defineConfig } from 'vite';

const rootDir = dirname(fileURLToPath(import.meta.url));

export default defineConfig({
  root: rootDir,
  plugins: [vue()],
  resolve: {
    // El alias real de la app: las propuestas usan componentes de src/web tal cual.
    alias: { '@': resolve(rootDir, '../../src/web') },
  },
  server: {
    host: '127.0.0.1',
    port: 5174,
    fs: { allow: [resolve(rootDir, '../..')] },
  },
  build: { outDir: resolve(rootDir, 'dist') },
});
