// Ce que les écrans partagent hors dessin : taille de la fenêtre, échelle de la scène
// 1920 × 824 (21:9) sur laquelle les écrans sont dessinés, et touches du clavier.
import { computed, onBeforeUnmount, onMounted, ref } from 'vue';

/** Scène des écrans refaits, en px : 1920 × 824 (21:9). */
export const SCENE_W = 1920;
export const SCENE_H = 824;

/** Échelle de la scène dans une fenêtre w × h : la scène entière tient dans la fenêtre. */
export const sceneScale = (w: number, h: number) => Math.min(w / SCENE_W, h / SCENE_H);

/**
 * Taille de la fenêtre, tenue à jour. La taille peut changer sans événement « resize »
 * (panneau masqué, onglet en arrière-plan) : la page est aussi observée.
 */
export function useWindowSize() {
  const size = ref({ w: window.innerWidth, h: window.innerHeight });
  const resize = () => { size.value = { w: window.innerWidth, h: window.innerHeight }; };
  let observer: ResizeObserver | undefined;
  onMounted(() => {
    window.addEventListener('resize', resize);
    observer = new ResizeObserver(resize);
    observer.observe(document.documentElement);
  });
  onBeforeUnmount(() => { window.removeEventListener('resize', resize); observer?.disconnect(); });
  return size;
}

/**
 * Scène 1920 × 824 mise à l'échelle de la fenêtre, sans bandes noires : s est l'échelle, w et h
 * la taille de la fenêtre en px de la scène. Sur un écran moins large (16:9) la scène gagne en
 * hauteur (h > 824), sur un écran plus large elle gagne en largeur (w > 1920).
 */
export function useScene() {
  const size = useWindowSize();
  return computed(() => {
    const s = sceneScale(size.value.w, size.value.h);
    return { s, w: size.value.w / s, h: size.value.h / s };
  });
}

/** Touches du clavier tant que le composant est affiché. */
export function useKeydown(handler: (e: KeyboardEvent) => void) {
  onMounted(() => window.addEventListener('keydown', handler));
  onBeforeUnmount(() => window.removeEventListener('keydown', handler));
}
