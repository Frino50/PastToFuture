import vue from '@vitejs/plugin-vue';
import { defineConfig } from 'vite';

export default defineConfig({
  plugins: [vue()],
  build: {
    target: 'es2022',
    // fichiers de Vite (scripts, WebAssembly) à part des assets du jeu (dist/assets/)
    assetsDir: 'bundle',
    // le jeu Rust (page principale) et la version Vue, gardée le temps de comparer les écrans
    rollupOptions: { input: { main: 'index.html', vue: 'vue/index.html' } },
  },
});
