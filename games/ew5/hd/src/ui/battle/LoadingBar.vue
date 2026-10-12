<script setup lang="ts">
/** Barre de chargement d'un niveau : seulement quand le joueur lance un niveau pas encore prêt. */
defineProps<{ progress: number }>();
</script>

<template>
  <div class="loading" role="progressbar" aria-label="Loading" :aria-valuenow="Math.round(progress * 100)" aria-valuemin="0" aria-valuemax="100">
    <div class="label">Loading</div>
    <div class="track"><div class="fill" :style="{ width: `${Math.max(2, progress * 100)}%` }" /></div>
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
.track {
  width: min(420px, 70vw); height: 16px; padding: 3px; box-sizing: border-box;
  border: 2px solid var(--gold-dark); border-radius: 3px;
  background: linear-gradient(#0d0a07, #1e1710);
  box-shadow: 0 0 0 1px #000, inset 0 1px 3px #000, 0 4px 10px rgba(0, 0, 0, 0.6);
}
.fill {
  height: 100%; border-radius: 1px;
  background: linear-gradient(#ffe08a, #d8a54a 55%, #9a6d28);
  box-shadow: 0 0 6px rgba(242, 207, 122, 0.5);
  transition: width 0.15s linear;
}
@keyframes show { from { opacity: 0; } to { opacity: 1; } }
@media (prefers-reduced-motion: reduce) { .fill { transition: none; } }
</style>
