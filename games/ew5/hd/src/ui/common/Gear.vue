<script setup lang="ts">
// Brique Gear : engrenage d'acier (frames/gear.svg), posé en absolu dans son parent : décor des
// écrans, et anneau denté de GearFrame. Ceux qui tournent (turn) sont du décor de fond et ne
// prennent pas les clics ; ceux des unités, compétences et objets (GearFrame) sont fixes.
defineProps<{
  /** diamètre en px de la scène (absent : donné par l'écran, ex. anneau de GearFrame) */
  size?: number;
  /** sens de rotation (un tour en 60 s, ou 45 s en sens inverse) ; absent : fixe */
  turn?: 'cw' | 'ccw';
  /** luminosité (les plus éloignés sont plus sombres) ; absent : 1 */
  light?: number;
  /** position dans le parent, en px (absent : donnée par la classe de l'écran) */
  left?: number; right?: number; top?: number; bottom?: number;
}>();

const px = (v?: number) => (v === undefined ? undefined : `${v}px`);
</script>

<template>
  <img class="ew-gear" :class="turn && `ew-${turn}`" src="/assets/ui/frames/gear.svg" alt="" draggable="false"
    :style="{ left: px(left), right: px(right), top: px(top), bottom: px(bottom), width: px(size), height: px(size), filter: light === undefined ? undefined : `brightness(${light})` }" />
</template>

<style>
.ew-gear { position: absolute; user-select: none; }
.ew-gear.ew-cw, .ew-gear.ew-ccw { pointer-events: none; }
@keyframes ew-spin { to { transform: rotate(360deg); } }
.ew-cw { animation: ew-spin 60s linear infinite; }
.ew-ccw { animation: ew-spin 45s linear infinite reverse; }
@media (prefers-reduced-motion: reduce) {
  .ew-cw, .ew-ccw { animation: none; }
}
</style>
