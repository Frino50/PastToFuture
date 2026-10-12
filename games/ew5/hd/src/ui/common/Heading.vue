<script setup lang="ts">
// Brique Heading : en-tête d'un panneau. Petite ligne en capitales (kicker, ou le slot kicker),
// grand titre cerclé d'encre, et filet d'acier dessous. Le slot aside se place à droite du
// titre, aligné en bas (difficulté du niveau).
import { computed } from 'vue';

const props = withDefaults(defineProps<{
  /** petite ligne au-dessus du titre (catégorie, rang…) */
  kicker?: string;
  /** taille de la petite ligne, en px */
  kickerSize?: number;
  title: string;
  /** taille du titre : en px, ou une valeur CSS (clamp…) */
  size?: number | string;
  /** couleur du titre */
  color?: string;
  /** espacement des lettres du titre, en px */
  tracking?: number;
  /** centré (fenêtres) ou aligné à gauche (fiches) */
  center?: boolean;
  /** écart entre la petite ligne et le titre, en px */
  titleGap?: number;
  /** filet sous le titre : rien, fondu vers la droite (left) ou fondu des deux côtés (center) */
  rule?: 'left' | 'center';
  /** filet left : couleur de son début (sinon acier) */
  ruleColor?: string;
  /** écart entre le titre et le filet, en px */
  ruleGap?: number;
}>(), { kicker: '', kickerSize: 19, size: 46, color: '#fff', tracking: 1.5, titleGap: 4, rule: undefined, ruleColor: undefined, ruleGap: 12 });

const ruleBackground = computed(() => {
  if (props.rule === 'center') return 'linear-gradient(90deg, transparent, #8f959a 30%, #8f959a 70%, transparent)';
  return props.ruleColor
    ? `linear-gradient(90deg, ${props.ruleColor}, #8f959a 45%, transparent)`
    : 'linear-gradient(90deg, #8f959a, #8f959a 40%, transparent)';
});
</script>

<template>
  <div class="ew-heading" :class="{ 'heading-center': center }">
    <div class="ew-heading-top">
      <div class="ew-heading-text">
        <div class="ew-kicker" :style="{ fontSize: `${kickerSize}px` }"><slot name="kicker">{{ kicker }}</slot></div>
        <h2 class="ew-title ew-ink"
          :style="{ marginTop: `${titleGap}px`, fontSize: typeof size === 'number' ? `${size}px` : size, color, letterSpacing: `${tracking}px` }">{{ title }}</h2>
      </div>
      <slot name="aside" />
    </div>
    <span v-if="rule" class="ew-rule" :style="{ marginTop: `${ruleGap}px`, background: ruleBackground }" />
  </div>
</template>

<style>
.ew-heading { align-self: stretch; }
.ew-heading-top { display: flex; align-items: flex-end; justify-content: space-between; gap: 30px; }
.ew-heading.heading-center .ew-heading-top { justify-content: center; text-align: center; }
.ew-heading-text { min-width: 0; }
.ew-kicker { font-family: Cinzel, 'Libre Caslon Text', Georgia, serif; font-weight: 800; letter-spacing: 4px; text-transform: uppercase; color: #b9b2a2; }
.ew-title { margin: 0; font-family: Cinzel, 'Libre Caslon Text', Georgia, serif; font-weight: 800; line-height: 1.15; }
.ew-rule { display: block; height: 4px; box-shadow: 0 2px 0 #07080a; }
</style>
