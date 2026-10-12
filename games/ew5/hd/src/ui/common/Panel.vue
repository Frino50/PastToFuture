<script setup lang="ts">
// Brique Panel : panneau de tôle (frames/steel-plate.svg) bordé d'acier (frames/steel-border.svg),
// avec une équerre de fer (frames/corner-bracket.svg) à chaque coin. Taille, marges intérieures
// et disposition du contenu : données par l'écran (classe ou style).
import { UI } from './menuData';
</script>

<template>
  <div class="ew-panel">
    <img v-for="n in 4" :key="n" class="ew-corner" :src="`${UI}/frames/corner-bracket.svg`" alt="" draggable="false"
      :style="{ [n === 1 || n === 4 ? 'left' : 'right']: '-26px', [n <= 2 ? 'top' : 'bottom']: '-26px', transform: `rotate(${(n - 1) * 90}deg)` }" />
    <slot />
  </div>
</template>

<!-- styles globaux et peu spécifiques : la classe de l'écran l'emporte (position, taille…) -->
<style>
.ew-panel {
  position: relative; box-sizing: border-box;
  border: 22px solid transparent;
  border-image: url(/assets/ui/frames/steel-border.svg) 40 / 22px round;
  background: url(/assets/ui/frames/steel-plate.svg) center / cover #1c1f22;
  background-clip: padding-box; background-origin: padding-box;
  filter: drop-shadow(0 8px 10px rgba(0, 0, 0, 0.75));
}
.ew-corner { position: absolute; width: 44px; height: 44px; pointer-events: none; }
</style>
