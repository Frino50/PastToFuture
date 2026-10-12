<script setup lang="ts">
// Brique ProgressBar : jauge remplie de gauche à droite. Cinq aspects : gold (progression d'une
// partie), life (vie du héros, rouge sous 40 %), spawn (renfort d'un groupe), mana, loading
// (chargement d'un niveau). La largeur est donnée par l'écran (classe ou style).
import { computed } from 'vue';

const props = withDefaults(defineProps<{
  /** remplissage, de 0 à 1 */
  value: number;
  look: 'gold' | 'life' | 'spawn' | 'mana' | 'loading';
  /** remplissage minimal affiché, de 0 à 1 (la barre de chargement n'est jamais vide) */
  min?: number;
  label?: string;
}>(), { min: 0, label: undefined });

const fill = computed(() => Math.max(props.min, Math.max(0, Math.min(1, props.value))));
</script>

<template>
  <span class="ew-progress" :class="`look-${look}`" role="progressbar" :aria-label="label" aria-valuemin="0" aria-valuemax="100"
    :aria-valuenow="Math.round(value * 100)">
    <span class="ew-progress-fill" :class="{ low: look === 'life' && value < 0.4 }" :style="{ width: `${fill * 100}%` }" />
  </span>
</template>

<style>
.ew-progress { display: block; background: #08090a; }
.ew-progress-fill { display: block; height: 100%; }
.ew-progress.look-gold { height: 16px; background: #1c1f22; box-shadow: 0 0 0 2px #8f959a, 0 0 0 4px #07080a; overflow: hidden; }
.ew-progress.look-gold .ew-progress-fill { background: linear-gradient(#ffe08a, #d99a1c 55%, #9c6410); }
.ew-progress.look-life { height: 12px; box-shadow: 0 0 0 2px #07080a, 0 0 0 4px #8f959a; }
.ew-progress.look-life .ew-progress-fill { background: #5fd04a; transition: width 0.15s linear; }
.ew-progress.look-life .ew-progress-fill.low { background: #ff4a34; }
.ew-progress.look-spawn { height: 7px; box-shadow: 0 0 0 2px #07080a, 0 0 0 3px #8f959a; }
.ew-progress.look-spawn .ew-progress-fill { background: #ffe04a; }
.ew-progress.look-mana { height: 14px; box-shadow: 0 0 0 2px #07080a, 0 0 0 4px #8f959a; }
.ew-progress.look-mana .ew-progress-fill { background: #4aa3ff; transition: width 0.15s linear; }
.ew-progress.look-loading {
  height: 16px; padding: 3px; box-sizing: border-box;
  border: 2px solid var(--gold-dark); border-radius: 3px;
  background: linear-gradient(#0d0a07, #1e1710);
  box-shadow: 0 0 0 1px #000, inset 0 1px 3px #000, 0 4px 10px rgba(0, 0, 0, 0.6);
}
.ew-progress.look-loading .ew-progress-fill {
  border-radius: 1px;
  background: linear-gradient(#ffe08a, #d8a54a 55%, #9a6d28);
  box-shadow: 0 0 6px rgba(242, 207, 122, 0.5);
  transition: width 0.15s linear;
}
@media (prefers-reduced-motion: reduce) { .ew-progress.look-loading .ew-progress-fill { transition: none; } }
</style>
