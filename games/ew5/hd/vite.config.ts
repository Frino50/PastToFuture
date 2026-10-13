import { defineConfig } from 'vite';

// Sert la page du jeu (index.html, le jeu compilé dans pkg/, les assets de public/) et construit
// le site à publier dans dist/.
export default defineConfig({
  build: {
    target: 'es2022',
    // fichiers de Vite (script, WebAssembly) à part des assets du jeu (dist/assets/)
    assetsDir: 'bundle',
  },
});
