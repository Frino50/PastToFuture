<script setup lang="ts">
// Brique GearFrame : cadre denté (frames/gear.svg) autour d'un médaillon rond : portrait,
// compétence, objet ou succès (layers), cadenas si verrouillé, ou contenu libre (slot).
// Le médaillon occupe les 68 % du centre. Ces engrenages sont fixes : seuls ceux du décor tournent.
// La taille est celle que l'écran donne au composant (classe ou style).
import { computed } from 'vue';
import Gear from './Gear.vue';
import Medallion from './Medallion.vue';
import { portraitOf, type GearLook } from './menuData';

const props = defineProps<{
  /** unité dont on affiche le portrait HD (0 ou absent : médaillon libre, contenu dans le slot) */
  unit?: number;
  /** image du médaillon en couches (compétence, objet, succès), étirées sur tout le médaillon */
  layers?: (string | null | undefined)[];
  /** cadenas au centre (unité, compétence ou succès verrouillé) */
  locked?: boolean;
  /** aspect de l'anneau : normal, choisi (doré), éteint, assombri */
  look?: GearLook;
  /** fond du médaillon */
  ground?: string;
  /** opacité du médaillon */
  fade?: number;
  /**
   * Anneau orné à la place de l'engrenage (écran Formation) : « crown » acier et or à quatre
   * pointes (unités équipées), « studs » acier riveté (réserve), « plate » plaque à huit pans (boutons).
   */
  ring?: 'crown' | 'studs' | 'plate';
}>();

const SHADOW = 'drop-shadow(0 0 3px rgba(0,0,0,0.95))';
const FILTER: Record<GearLook, string> = {
  normal: SHADOW,
  selected: 'sepia(1) saturate(2.4) brightness(1.1) drop-shadow(0 0 4px #ffd24a) drop-shadow(0 0 4px #ffb000)',
  off: `brightness(0.4) ${SHADOW}`,
  dim: `brightness(0.55) ${SHADOW}`,
};
const portrait = computed(() => (props.unit ? portraitOf(props.unit) : null));
</script>

<template>
  <span class="gear">
    <span class="medal" :style="{ background: ground ?? '#0b0908', opacity: fade ?? 1 }">
      <Medallion v-if="portrait" cover :layers="[portrait.bg, portrait.fg]" />
      <Medallion v-if="layers" :layers="layers" />
      <svg v-if="locked" width="34" height="34" viewBox="0 0 24 24" fill="#5b5148" stroke="#0b0908"
        stroke-width="1.5" stroke-linejoin="round" aria-hidden="true">
        <path d="M8 11V8a4 4 0 0 1 8 0v3" fill="none" stroke="#7a6f63" stroke-width="2.5" />
        <rect x="5" y="11" width="14" height="10" rx="1" />
      </svg>
      <slot />
    </span>
    <svg v-if="ring" class="band" :class="look ?? 'normal'" viewBox="0 0 100 100" aria-hidden="true">
      <template v-if="ring === 'crown'">
        <circle cx="50" cy="50" r="38.5" class="steel wide" />
        <path transform="rotate(0 50 50)" d="M50 1.5 L55 9.5 L50 14 L45 9.5Z" class="gold" /><path transform="rotate(45 50 50)" d="M50 6.5 L53 11 L50 13.5 L47 11Z" class="steel" /><path transform="rotate(90 50 50)" d="M50 1.5 L55 9.5 L50 14 L45 9.5Z" class="gold" /><path transform="rotate(135 50 50)" d="M50 6.5 L53 11 L50 13.5 L47 11Z" class="steel" /><path transform="rotate(180 50 50)" d="M50 1.5 L55 9.5 L50 14 L45 9.5Z" class="gold" /><path transform="rotate(225 50 50)" d="M50 6.5 L53 11 L50 13.5 L47 11Z" class="steel" /><path transform="rotate(270 50 50)" d="M50 1.5 L55 9.5 L50 14 L45 9.5Z" class="gold" /><path transform="rotate(315 50 50)" d="M50 6.5 L53 11 L50 13.5 L47 11Z" class="steel" />
<circle cx="50" cy="50" r="38.5" class="ticks" />
        <path d="M9.1 50 A40.9 40.9 0 0 1 90.9 50" class="hi" />
        <path d="M13.9 50 A36.1 36.1 0 0 0 86.1 50" class="lo" />
        <path d="M22 26 l4 -3 M73 79 l5 -2 M80 31 l-3 -4 M19 68 l3 4 M61 12.5 l4 1.5" class="scratch" />
        <circle cx="50" cy="50" r="42" class="line gold-line" />
        <circle cx="50" cy="50" r="35" class="line gold-line" />
      </template>
      <template v-else-if="ring === 'studs'">
        <circle cx="50" cy="50" r="38.2" class="steel wide" />
        <circle cx="50" cy="50" r="38.2" class="groove" />
        <circle cx="50" cy="50" r="38.2" class="ticks fine" />
        <path d="M9.399999999999997 50 A40.6 40.6 0 0 1 90.60000000000001 50" class="hi" />
        <path d="M14.199999999999998 50 A35.800000000000004 35.800000000000004 0 0 0 85.8 50" class="lo" />
        <path d="M22 26 l4 -3 M73 79 l5 -2 M80 31 l-3 -4 M19 68 l3 4 M61 12.5 l4 1.5" class="scratch" />
        <circle cx="88.2" cy="50.0" r="1.9" class="rivet" /><circle cx="83.1" cy="69.1" r="1.9" class="rivet" /><circle cx="69.1" cy="83.1" r="1.9" class="rivet" /><circle cx="50.0" cy="88.2" r="1.9" class="rivet" /><circle cx="30.9" cy="83.1" r="1.9" class="rivet" /><circle cx="16.9" cy="69.1" r="1.9" class="rivet" /><circle cx="11.8" cy="50.0" r="1.9" class="rivet" /><circle cx="16.9" cy="30.9" r="1.9" class="rivet" /><circle cx="30.9" cy="16.9" r="1.9" class="rivet" /><circle cx="50.0" cy="11.8" r="1.9" class="rivet" /><circle cx="69.1" cy="16.9" r="1.9" class="rivet" /><circle cx="83.1" cy="30.9" r="1.9" class="rivet" />
      </template>
      <template v-else>
        <path fill-rule="evenodd" class="steel" d="M92.7,67.2 L68.0,92.3 L32.8,92.7 L7.7,68.0 L7.3,32.8 L32.0,7.7 L67.2,7.3 L92.3,32.0Z M50 16 a34 34 0 1 0 0.01 0Z" />
        <circle cx="50" cy="50" r="34.8" class="line gold-line" />
        <circle cx="50" cy="50" r="37.5" class="groove" />
        <path d="M14 36 L36 14 M64 14 L86 36" class="hi" />
        <path d="M14 64 L36 86 M64 86 L86 64" class="lo" />
        <path d="M24 30 l5 -4 M70 80 l6 -3 M78 24 l-3 -5 M22 74 l4 3" class="scratch" />
        <circle cx="87.6" cy="65.2" r="1.7" class="rivet" /><circle cx="65.8" cy="87.3" r="1.7" class="rivet" /><circle cx="34.8" cy="87.6" r="1.7" class="rivet" /><circle cx="12.7" cy="65.8" r="1.7" class="rivet" /><circle cx="12.4" cy="34.8" r="1.7" class="rivet" /><circle cx="34.2" cy="12.7" r="1.7" class="rivet" /><circle cx="65.2" cy="12.4" r="1.7" class="rivet" /><circle cx="87.3" cy="34.2" r="1.7" class="rivet" />
      </template>
    </svg>
    <Gear v-else class="ring" :style="{ filter: FILTER[look ?? 'normal'] }" />
    <slot name="over" />
  </span>
</template>

<style scoped>
.gear { position: relative; display: block; flex: none; }
.medal {
  position: absolute; left: 16%; top: 16%; width: 68%; height: 68%; border-radius: 50%; overflow: hidden;
  display: flex; align-items: center; justify-content: center; text-align: center;
}
.ring { position: absolute; left: 0; top: 0; width: 100%; height: 100%; user-select: none; pointer-events: none; }
/* anneaux ornés de la Formation : acier cerclé de noir, or quand l'unité est choisie */
.band { position: absolute; inset: 0; width: 100%; height: 100%; overflow: visible; pointer-events: none; filter: drop-shadow(0 2px 3px rgba(0, 0, 0, 0.8)); --steel: #8f959a; --gold: #d9a93a; }
.band .steel { fill: var(--steel); stroke: #07080a; stroke-width: 1.4; stroke-linejoin: round; }
.band .steel.wide { fill: none; stroke: var(--steel); stroke-width: 7; paint-order: normal; filter: drop-shadow(0 0 0.8px #07080a) drop-shadow(0 0 0.8px #07080a); }
.band .gold { fill: var(--gold); stroke: #07080a; stroke-width: 1.4; stroke-linejoin: round; }
.band .line { fill: none; stroke-width: 1.3; }
.band .gold-line { stroke: var(--gold); }
.band .groove { fill: none; stroke: #4b5055; stroke-width: 1.2; }
.band .ticks { fill: none; stroke: #2c3034; stroke-width: 3; stroke-dasharray: 0.7 3.3; opacity: 0.75; }
.band .ticks.fine { stroke-width: 5; stroke-dasharray: 0.5 9.5; opacity: 0.5; }
.band .hi { fill: none; stroke: #fff; stroke-width: 1.1; stroke-linecap: round; opacity: 0.6; }
.band .lo { fill: none; stroke: #000; stroke-width: 1.3; stroke-linecap: round; opacity: 0.45; }
.band .scratch { fill: none; stroke: #23272a; stroke-width: 0.7; stroke-linecap: round; opacity: 0.8; }
.band .rivet { fill: #dfe3e5; stroke: #07080a; stroke-width: 0.9; }
.band.selected { --steel: #ffd23f; --gold: #fff3b0; filter: drop-shadow(0 0 4px #ffd24a) drop-shadow(0 0 5px #ffb000); }
.band.off, .band.dim { --steel: #4a4f54; --gold: #6b5a2c; }
</style>
