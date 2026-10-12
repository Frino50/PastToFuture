<script setup lang="ts">
// Brique MenuButton : bouton parchemin (frames/button-1.svg à button-4.svg, quatre teintes).
// Le texte est dans le slot ; disabled, title, aria-* et @click passent tels quels au <button>.
// Survol : un peu plus clair ; désactivé : grisé.
withDefaults(defineProps<{
  /** teinte du parchemin : 1 à 4 (frames/button-<n>.svg) */
  variant?: 1 | 2 | 3 | 4;
  /** largeur en px de la scène (sinon : celle du texte, ou la classe de l'écran) */
  width?: number;
  /** hauteur en px de la scène */
  height?: number;
  /** taille du texte en px */
  fontSize?: number;
}>(), { variant: 1, width: undefined, height: 54, fontSize: 22 });
</script>

<template>
  <button type="button" class="ew-btn" :class="`ew-b${variant}`"
    :style="{ width: width === undefined ? undefined : `${width}px`, height: `${height}px`, fontSize: `${fontSize}px` }">
    <slot />
  </button>
</template>

<style>
/* Le parchemin (--ew-btn-image) est redonné au survol par une règle plus spécifique que la remise
   à zéro des boutons de screen.css (.ew-screen button:hover) : il reste visible quel que soit
   l'ordre de chargement des feuilles de style. */
.ew-screen button.ew-btn {
  --ew-btn-image: url(/assets/ui/frames/button-1.svg);
  background: var(--ew-btn-image) center / 100% 100% no-repeat;
  color: #1c140a; font-weight: 700;
  filter: drop-shadow(0 4px 3px rgba(0, 0, 0, 0.7));
}
.ew-screen button.ew-b2 { --ew-btn-image: url(/assets/ui/frames/button-2.svg); }
.ew-screen button.ew-b3 { --ew-btn-image: url(/assets/ui/frames/button-3.svg); }
.ew-screen button.ew-b4 { --ew-btn-image: url(/assets/ui/frames/button-4.svg); }
.ew-screen button.ew-btn:hover {
  background: var(--ew-btn-image) center / 100% 100% no-repeat;
  filter: brightness(1.12) drop-shadow(0 4px 3px rgba(0, 0, 0, 0.7));
}
.ew-screen button.ew-btn:disabled { color: #4a4236; filter: grayscale(0.6) brightness(0.7); }
</style>
