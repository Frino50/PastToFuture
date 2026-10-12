<script setup lang="ts">
// Brique Dialog : fenêtre ouverte par-dessus l'écran (choix d'un niveau, menu de bataille,
// résultats, confirmation). Calque assombri sur toute la fenêtre, et au centre un Panel dont le
// contenu s'empile en colonne. Le panneau est dessiné en px de la scène 1920 × 824 et mis à
// l'échelle de la fenêtre comme les autres écrans.
// Un clic à côté du panneau émet close (l'écran choisit d'y répondre ou non).
import Panel from './Panel.vue';
import { useScene } from './useScene';
import './screen.css';

withDefaults(defineProps<{
  /** nom de la fenêtre (lecteurs d'écran) */
  label: string;
  /** largeur du panneau : px de la scène, ou valeur CSS */
  width: number | string;
  /** marges intérieures du panneau (CSS) */
  padding: string;
  /** écart entre les éléments du panneau, en px */
  gap: number;
  /** éléments centrés (sinon étirés sur toute la largeur) */
  center?: boolean;
  /** assombrissement du calque, de 0 à 1 */
  shade?: number;
  /** panneau à l'échelle de la scène (sinon en px de la fenêtre) */
  scaled?: boolean;
}>(), { center: false, shade: 0.6, scaled: true });
const emit = defineEmits<{ close: [] }>();

const scene = useScene();
</script>

<template>
  <div class="ew-screen ew-veil" role="dialog" :aria-label="label" :style="{ background: `rgba(0, 0, 0, ${shade})` }"
    @click.self="emit('close')">
    <Panel class="ew-dialog" :class="{ 'dialog-center': center }" :style="{
      width: typeof width === 'number' ? `${width}px` : width, padding, gap: `${gap}px`,
      transform: scaled ? `scale(${scene.s})` : undefined,
    }">
      <slot />
    </Panel>
  </div>
</template>

<style>
.ew-veil { position: fixed; inset: 0; z-index: 6; display: grid; place-items: center; }
.ew-dialog { display: flex; flex-direction: column; }
.ew-dialog.dialog-center { align-items: center; }
</style>
