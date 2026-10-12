<script setup lang="ts">
// Brique MenuScreen : gabarit des écrans plein écran (héros, formation, compétences, accessoires,
// succès, options, crédits). Fond bois 21:9 (art/fonds/bois-21x9.png), engrenages de décor qui
// tournent derrière les panneaux, poutre du titre, zone centrale (slot par défaut) et poutre des
// boutons (slot bar) ; le message qui s'efface (menuState.ts) s'affiche en haut.
// La scène est dessinée pour 1920 × 824 (21:9) et mise à l'échelle de la fenêtre sans bandes
// noires (useScene) : la zone centrale prend la place en plus.
import Gear from './Gear.vue';
import Panel from './Panel.vue';
import { UI } from './menuData';
import { toast } from './menuState';
import { useScene } from './useScene';
import './screen.css';

/** Engrenage du décor : props de Gear. */
export interface DecorGear {
  /** sens de rotation */
  turn: 'cw' | 'ccw';
  size: number;
  /** luminosité (les plus éloignés sont plus sombres) */
  light: number;
  left?: number; right?: number; top?: number; bottom?: number;
}

defineProps<{
  title: string;
  /** engrenages du décor, en px de la scène */
  decor: DecorGear[];
  /** largeur de la poutre des boutons */
  barWidth: number;
  /** largeur de la poutre du titre (620 par défaut) */
  titleWidth?: number;
}>();

const scene = useScene();
</script>

<template>
  <div class="ew-screen menu-screen" :style="{ backgroundImage: `radial-gradient(ellipse at 50% 45%, rgba(0,0,0,0) 40%, rgba(0,0,0,0.75) 100%), url(${UI}/backgrounds/wood.avif)` }">
    <div class="stage" :style="{ width: `${scene.w}px`, height: `${scene.h}px`, transform: `scale(${scene.s})` }">
      <Gear v-for="(g, i) in decor" :key="i" v-bind="g" />

      <div class="beam title">
        <Panel class="title-panel" :style="{ width: `${titleWidth ?? 620}px` }">
          <h1 class="ew-ink">{{ title }}</h1>
        </Panel>
      </div>
      <div class="middle"><slot /></div>
      <div class="beam bar">
        <Panel class="bar-panel" :style="{ width: `${barWidth}px` }">
          <slot name="bar" />
        </Panel>
      </div>
    </div>
    <Transition name="toast">
      <div v-if="toast" :key="toast.key" class="toast ew-ink" role="status">{{ toast.text }}</div>
    </Transition>
  </div>
</template>

<style scoped>
.menu-screen { position: fixed; inset: 0; overflow: hidden; z-index: 5; background: center / cover #17120d; }
.stage {
  position: absolute; left: 0; top: 0; transform-origin: 0 0; overflow: hidden;
  box-sizing: border-box; padding: 22px; display: flex; flex-direction: column; gap: 10px;
}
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
