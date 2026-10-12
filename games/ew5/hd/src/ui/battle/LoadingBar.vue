<script setup lang="ts">
/** Barre de chargement d'un niveau : seulement quand le joueur lance un niveau pas encore prêt. */
import ProgressBar from '../common/ProgressBar.vue';

defineProps<{ progress: number }>();
</script>

<template>
  <div class="loading">
    <div class="label">Loading</div>
    <ProgressBar class="track" look="loading" label="Loading" :value="progress" :min="0.02" />
  </div>
</template>

<style scoped>
.loading {
  position: fixed; inset: 0; z-index: 101; pointer-events: none;
  display: flex; flex-direction: column; align-items: center; justify-content: center; gap: 10px;
  background: rgba(0, 0, 0, 0.45);
  /* n'apparaît qu'après un instant : rien ne clignote si le niveau finit tout de suite */
  animation: show 0.2s 0.15s both;
}
.label {
  font-family: Cinzel, 'Libre Caslon Text', Georgia, serif; font-weight: 800; font-size: 20px;
  letter-spacing: 4px; text-transform: uppercase; color: var(--gold); text-shadow: 0 2px 4px #000;
}
.track { width: min(420px, 70vw); }
@keyframes show { from { opacity: 0; } to { opacity: 1; } }
</style>
