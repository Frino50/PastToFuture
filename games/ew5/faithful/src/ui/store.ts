// État partagé avec les écrans Vue restants (chargement, erreur, panneau de performance).
// L'interface du jeu, elle, est celle de l'original, pilotée directement (flash.ts).
import { reactive } from 'vue';

export const ui = reactive({
  loading: true,
  error: '',
  // Réglages
  smooth: true,
  autoQuality: true,
  showPerf: false,
  perf: { fps: 0, refresh: 0, p95: 0, cpu: 0, sim: 0, units: 0, pieces: 0, scale: 1 },
});
