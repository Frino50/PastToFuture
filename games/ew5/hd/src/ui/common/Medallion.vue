<script setup lang="ts">
// Brique Medallion : une image faite de couches posées l'une sur l'autre (fond de famille puis
// portrait, disque de couleur puis icône de compétence, fond commun puis objet), rangée dans une
// case carrée ou ronde, avec ou sans anneau.
// Avec size : case de size × size px ; sans : elle remplit son parent (positionné).
// Le slot se pose par-dessus les couches (image recadrée à la main, par exemple).
defineProps<{
  /** adresses des couches, du fond vers le dessus (les vides sont sautées) */
  layers: (string | null | undefined)[];
  /** côté en px de la scène ; absent : remplit le parent */
  size?: number;
  /** case ronde, sur fond noir */
  round?: boolean;
  /** anneau autour de la case ronde : acier, or (choisi), rouge (boss), rouge qui bat (danger) */
  ring?: 'steel' | 'gold' | 'red' | 'danger';
  /** images recadrées pour couvrir la case (portraits) plutôt qu'étirées */
  cover?: boolean;
}>();
</script>

<template>
  <span class="ew-medallion" :class="[{ 'medallion-round': round, 'medallion-fill': size === undefined, 'medallion-cover': cover }, ring && `medallion-ring-${ring}`]"
    :style="size === undefined ? undefined : { width: `${size}px`, height: `${size}px` }">
    <template v-for="(src, i) in layers" :key="i"><img v-if="src" :src="src" alt="" draggable="false" /></template>
    <slot />
  </span>
</template>

<style>
.ew-medallion { position: relative; display: block; }
.ew-medallion.medallion-fill { position: absolute; inset: 0; }
.ew-medallion > img { position: absolute; inset: 0; width: 100%; height: 100%; user-select: none; }
.ew-medallion.medallion-cover > img { object-fit: cover; }
.ew-medallion.medallion-round { border-radius: 50%; overflow: hidden; background: #08090a; }
.ew-medallion.medallion-ring-steel { box-shadow: 0 0 0 3px #07080a, 0 0 0 7px #8f959a, 0 0 0 10px #07080a; }
.ew-medallion.medallion-ring-gold { box-shadow: 0 0 0 3px #07080a, 0 0 0 8px #ffd23f, 0 0 0 11px #07080a, 0 0 16px 8px rgba(255, 210, 63, 0.55); }
.ew-medallion.medallion-ring-red { box-shadow: 0 0 0 3px #07080a, 0 0 0 7px #ff5a44, 0 0 0 10px #07080a; }
.ew-medallion.medallion-ring-danger { animation: ew-danger 0.7s ease-in-out infinite alternate; }
@keyframes ew-danger {
  from { box-shadow: 0 0 0 3px #07080a, 0 0 0 7px #8f959a, 0 0 0 10px #07080a; }
  to { box-shadow: 0 0 0 3px #07080a, 0 0 0 8px #ff4a34, 0 0 0 11px #07080a, 0 0 18px 10px rgba(255, 74, 52, 0.7); }
}
@media (prefers-reduced-motion: reduce) {
  .ew-medallion.medallion-ring-danger { animation: none; box-shadow: 0 0 0 3px #07080a, 0 0 0 8px #ff4a34, 0 0 0 11px #07080a; }
}
</style>
