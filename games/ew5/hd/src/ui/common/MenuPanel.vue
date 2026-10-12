<script setup lang="ts">
// Panneau de tôle bordé d'acier, avec une équerre de fer à chaque coin.
import { UI } from './menuData';
</script>

<template>
  <div class="ew-panel">
    <img v-for="n in 4" :key="n" class="ew-corner" :src="`${UI}/frames/corner-bracket.svg`" alt="" draggable="false"
      :style="{ [n === 1 || n === 4 ? 'left' : 'right']: '-26px', [n <= 2 ? 'top' : 'bottom']: '-26px', transform: `rotate(${(n - 1) * 90}deg)` }" />
    <slot />
  </div>
</template>
