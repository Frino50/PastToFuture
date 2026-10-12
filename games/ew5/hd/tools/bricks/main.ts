// Page de démonstration des briques d'interface (src/ui/common/), dans le même état que
// l'essai de la version Rust (app/tests/bricks.rs) : référence pour comparer les deux rendus.
// pnpm --filter ew5-hd dev, puis /tools/bricks/ (fenêtre de 1920 × 824 : échelle 1).
import { createApp } from 'vue';
import '../../src/style.css';
import Gallery from './Gallery.vue';

createApp(Gallery).mount('#app');
