<script setup lang="ts">
// Barre du bas de la carte du monde et des écrans de zone (Back y remplace Quit), d'après la maquette art/maquettes/ecrans/WorldMap.dc.html :
// Formation, Achievement, Options et Credits à gauche, Quit séparé à droite, sur une tôle
// encadrée, avec trois engrenages qui tournent derrière. Elle remplace les boutons d'origine de
// la carte. Dessinée pour 1920 × 824 comme les autres écrans, mise à l'échelle de la fenêtre et
// collée en bas de l'écran de la carte (WorldMapScreen.vue) ; les écrans ouverts par-dessus
// (formation, options, crédits, choix du niveau) la recouvrent.
import { onBeforeUnmount, onMounted, ref } from 'vue';
import type { MapActions } from '../store';
import MenuPanel from '../common/MenuPanel.vue';
import { UI } from '../common/menuData';
import '../common/menu.css';

defineProps<{ actions: MapActions }>();

const W = 1920, H = 824;
const stage = ref({ w: W, s: 1 });
function layout() {
  const s = Math.min(window.innerWidth / W, window.innerHeight / H);
  stage.value = { w: window.innerWidth / s, s };
}
layout();
let observer: ResizeObserver | undefined;
onMounted(() => {
  window.addEventListener('resize', layout);
  observer = new ResizeObserver(layout);
  observer.observe(document.documentElement);
});
onBeforeUnmount(() => { window.removeEventListener('resize', layout); observer?.disconnect(); });

const gear = `${UI}/frames/gear.svg`;
</script>

<template>
  <div class="ew-screen map-bar" :style="{ width: `${stage.w}px`, transform: `scale(${stage.s})` }">
    <img class="decor ew-cw" :src="gear" alt="" draggable="false" style="left: 150px; bottom: -150px; width: 330px; height: 330px; filter: brightness(0.6)" />
    <img class="decor ew-ccw" :src="gear" alt="" draggable="false" style="left: 432px; bottom: -84px; width: 170px; height: 170px; filter: brightness(0.5)" />
    <img class="decor ew-ccw" :src="gear" alt="" draggable="false" style="right: 60px; bottom: -120px; width: 240px; height: 240px; filter: brightness(0.65)" />
    <div class="row">
      <MenuPanel class="bar">
        <div class="left">
          <button type="button" class="ew-btn ew-b1" @click="actions.formation()">Formation</button>
          <button type="button" class="ew-btn ew-b2" @click="actions.achievements()">Achievement</button>
          <button type="button" class="ew-btn ew-b3" @click="actions.options()">Options</button>
          <button type="button" class="ew-btn ew-b4" @click="actions.credits()">Credits</button>
        </div>
        <button v-if="actions.back" type="button" class="ew-btn ew-b2" @click="actions.back()">Back</button>
        <button v-else type="button" class="ew-btn ew-b2" @click="actions.quit()">Quit</button>
      </MenuPanel>
    </div>
  </div>
</template>

<style scoped>
.map-bar {
  position: absolute; left: 0; bottom: 0; height: 330px; transform-origin: 0 100%; overflow: hidden; pointer-events: none;
  font-family: 'Libre Caslon Text', 'Book Antiqua', Palatino, Georgia, serif; color: #e6dcc4; line-height: normal;
}
.decor { position: absolute; user-select: none; }
.row { position: absolute; left: 0; right: 0; bottom: 22px; display: flex; justify-content: center; }
.bar {
  width: 1620px; height: 84px; padding: 0 30px; pointer-events: auto;
  display: flex; align-items: center; justify-content: space-between;
}
.left { display: flex; gap: 22px; }
.ew-btn { width: 250px; }
</style>
