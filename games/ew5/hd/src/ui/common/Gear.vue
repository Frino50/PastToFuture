<script setup lang="ts">
// Brique Gear : engrenage d'acier fixe (frames/gear.svg), posé en absolu dans son parent :
// engrenage au-dessus des grands portraits, anneau denté de GearFrame. Position (et taille si
// size est absent) : données par l'écran.
import { UI } from './menuData';

defineProps<{
  /** diamètre en px de la scène */
  size?: number;
}>();
</script>

<template>
  <img class="ew-gear" :src="`${UI}/frames/gear.svg`" alt="" draggable="false"
    :style="size === undefined ? undefined : { width: `${size}px`, height: `${size}px` }" />
</template>

<style>
.ew-gear { position: absolute; user-select: none; }
</style>
