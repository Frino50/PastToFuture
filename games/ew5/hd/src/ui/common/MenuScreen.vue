<script setup lang="ts">
// Gabarit commun des écrans Formation, Skills et Accessory : fond bois 21:9 (art/fonds/bois-21x9.png),
// engrenages de décor qui tournent derrière les panneaux, poutre du titre, zone centrale et
// poutre des boutons.
// La scène est dessinée pour 1920 × 824 (21:9). Elle est mise à l'échelle de la fenêtre sans
// bandes noires : sur un écran moins large (16:9) elle gagne en hauteur, sur un écran plus
// large elle gagne en largeur, et la zone centrale prend la place en plus.
import { onBeforeUnmount, onMounted, ref } from 'vue';
import MenuPanel from './MenuPanel.vue';
import { UI } from './menuData';
import { toast } from './menuState';
import './menu.css';

export interface DecorGear {
  /** sens de rotation */
  turn: 'cw' | 'ccw';
  size: number;
  /** luminosité (les plus éloignés sont plus sombres) */
  light: number;
  left?: number; right?: number; top?: number; bottom?: number;
}

defineProps<{ title: string; decor: DecorGear[]; barWidth: number; /** largeur de la poutre du titre (620 par défaut) */ titleWidth?: number }>();

const W = 1920, H = 824;
const stage = ref({ w: W, h: H, s: 1 });
function layout() {
  const s = Math.min(window.innerWidth / W, window.innerHeight / H);
  stage.value = { w: window.innerWidth / s, h: window.innerHeight / s, s };
}
layout();
// la taille peut changer sans événement « resize » (panneau masqué, onglet en arrière-plan)
let observer: ResizeObserver | undefined;
onMounted(() => {
  window.addEventListener('resize', layout);
  observer = new ResizeObserver(layout);
  observer.observe(document.documentElement);
});
onBeforeUnmount(() => { window.removeEventListener('resize', layout); observer?.disconnect(); });

const px = (v?: number) => (v === undefined ? undefined : `${v}px`);
</script>

<template>
  <div class="ew-screen" :style="{ backgroundImage: `radial-gradient(ellipse at 50% 45%, rgba(0,0,0,0) 40%, rgba(0,0,0,0.75) 100%), url(${UI}/backgrounds/wood.avif)` }">
    <div class="stage" :style="{ width: `${stage.w}px`, height: `${stage.h}px`, transform: `scale(${stage.s})` }">
      <img v-for="(g, i) in decor" :key="i" class="decor" :class="`ew-${g.turn}`" :src="`${UI}/frames/gear.svg`" alt="" draggable="false"
        :style="{ left: px(g.left), right: px(g.right), top: px(g.top), bottom: px(g.bottom), width: px(g.size), height: px(g.size), filter: `brightness(${g.light})` }" />

      <div class="beam title">
        <MenuPanel class="title-panel" :style="{ width: `${titleWidth ?? 620}px` }">
          <h1 class="ew-ink">{{ title }}</h1>
        </MenuPanel>
        <slot name="title" />
      </div>
      <slot name="row" />
      <div class="middle"><slot /></div>
      <div class="beam bar">
        <MenuPanel class="bar-panel" :style="{ width: `${barWidth}px` }">
          <slot name="bar" />
        </MenuPanel>
      </div>
    </div>
    <Transition name="toast">
      <div v-if="toast" :key="toast.key" class="toast ew-ink" role="status">{{ toast.text }}</div>
    </Transition>
  </div>
</template>

<style scoped>
.ew-screen {
  position: fixed; inset: 0; overflow: hidden; z-index: 5;
  background: center / cover #17120d;
  font-family: 'Libre Caslon Text', 'Book Antiqua', Palatino, Georgia, serif; color: #e6dcc4; line-height: normal;
}
.stage {
  position: absolute; left: 0; top: 0; transform-origin: 0 0; overflow: hidden;
  box-sizing: border-box; padding: 22px; display: flex; flex-direction: column; gap: 10px;
}
.decor { position: absolute; user-select: none; pointer-events: none; }
.beam { position: relative; flex: none; display: flex; justify-content: center; }
.title { height: 74px; }
.title-panel { height: 74px; display: flex; align-items: center; justify-content: center; }
h1 {
  margin: 0; font-family: Cinzel, 'Libre Caslon Text', Georgia, serif; font-weight: 800; font-size: 34px;
  letter-spacing: 3px; line-height: 1; color: #e6dcc4; text-transform: uppercase;
}
.middle { position: relative; flex-grow: 1; min-height: 0; display: flex; gap: 14px; }
.bar { height: 84px; }
.bar-panel { height: 84px; padding: 0 30px; display: flex; align-items: center; justify-content: space-between; gap: 24px; }
.toast {
  position: absolute; left: 50%; top: 13%; transform: translateX(-50%); pointer-events: none; white-space: nowrap;
  font-size: clamp(16px, 2.2vw, 34px); font-weight: 700; color: #ffe08a;
}
.toast-leave-active { transition: opacity 0.9s linear; }
.toast-leave-to { opacity: 0; }
</style>
