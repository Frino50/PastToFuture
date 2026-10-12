<script setup lang="ts">
// Barre du bas de la carte du monde et des écrans de zone (Back y remplace Quit), d'après la maquette art/maquettes/ecrans/WorldMap.dc.html :
// Formation, Achievement, Options et Credits à gauche, Quit séparé à droite, sur une tôle
// encadrée, avec trois engrenages qui tournent derrière. Elle remplace les boutons d'origine de
// la carte. Dessinée pour 1920 × 824 comme les autres écrans, mise à l'échelle de la fenêtre et
// collée en bas de l'écran de la carte (WorldMapScreen.vue) ; les écrans ouverts par-dessus
// (formation, options, crédits, choix du niveau) la recouvrent.
import type { MapActions } from '../store';
import Gear from '../common/Gear.vue';
import MenuButton from '../common/MenuButton.vue';
import Panel from '../common/Panel.vue';
import { useScene } from '../common/useScene';
import '../common/screen.css';

defineProps<{ actions: MapActions }>();

const scene = useScene();
</script>

<template>
  <div class="ew-screen map-bar" :style="{ width: `${scene.w}px`, transform: `scale(${scene.s})` }">
    <Gear turn="cw" :left="150" :bottom="-150" :size="330" :light="0.6" />
    <Gear turn="ccw" :left="432" :bottom="-84" :size="170" :light="0.5" />
    <Gear turn="ccw" :right="60" :bottom="-120" :size="240" :light="0.65" />
    <div class="row">
      <Panel class="bar">
        <div class="left">
          <MenuButton :variant="1" :width="250" @click="actions.formation()">Formation</MenuButton>
          <MenuButton :variant="2" :width="250" @click="actions.achievements()">Achievement</MenuButton>
          <MenuButton :variant="3" :width="250" @click="actions.options()">Options</MenuButton>
          <MenuButton :variant="4" :width="250" @click="actions.credits()">Credits</MenuButton>
        </div>
        <MenuButton v-if="actions.back" :variant="2" :width="250" @click="actions.back()">Back</MenuButton>
        <MenuButton v-else :variant="2" :width="250" @click="actions.quit()">Quit</MenuButton>
      </Panel>
    </div>
  </div>
</template>

<style scoped>
.map-bar { position: absolute; left: 0; bottom: 0; height: 330px; transform-origin: 0 100%; overflow: hidden; pointer-events: none; }
.row { position: absolute; left: 0; right: 0; bottom: 22px; display: flex; justify-content: center; }
.bar {
  width: 1620px; height: 84px; padding: 0 30px; pointer-events: auto;
  display: flex; align-items: center; justify-content: space-between;
}
.left { display: flex; gap: 22px; }
</style>
