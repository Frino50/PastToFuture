<script setup lang="ts">
// Brique Board : plaque noire cerclée d'acier (fiches de statistiques, objectifs, ordres…).
// Avec tag : petite étiquette noire centrée en bas d'un engrenage (MAX, coût, nombre en
// réserve, progression) ; sa place verticale et sa largeur sont données par l'écran.
defineProps<{ tag?: boolean }>();
</script>

<template>
  <span v-if="tag" class="ew-tag"><slot /></span>
  <div v-else class="ew-board"><slot /></div>
</template>

<style>
.ew-board { background: #08090a; box-shadow: 0 0 0 3px #07080a, 0 0 0 6px #8f959a, 0 0 0 9px #07080a; }
.ew-tag {
  position: absolute; left: 50%; transform: translateX(-50%); padding: 2px 0;
  background: #08090a; box-shadow: 0 0 0 2px #8f959a, 0 0 0 5px #07080a;
  color: #fff; font-weight: 700; text-align: center;
}
</style>
