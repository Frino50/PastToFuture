<script setup lang="ts">
// Menu de bataille (battle_menu_mc, BattleMenu.as) : la bataille est en pause derrière, assombrie.
// Resume, la vitesse (× 1, × 2 ou × 3 ; la touche M passe à la suivante) et Give Up, qui affiche les résultats comme
// une défaite. Échap, P ou un clic à côté du panneau reprennent la bataille.
// Dessiné pour 1920 × 824 comme les autres écrans, mis à l'échelle de la fenêtre.
import { onBeforeUnmount, onMounted, ref } from 'vue';
import type { BattleMenuActions } from '../store';
import { ui } from '../store';
import MenuPanel from '../common/MenuPanel.vue';
import '../common/menu.css';

const props = defineProps<{ actions: BattleMenuActions }>();

const W = 1920, H = 824;
const scale = ref(1);
function layout() { scale.value = Math.min(window.innerWidth / W, window.innerHeight / H); }
layout();
function key(e: KeyboardEvent) {
  if (e.repeat) return;
  if (e.code === 'Escape' || e.code === 'KeyP') props.actions.resume();
  else if (e.code === 'KeyM') props.actions.setSpeed(ui.battleSpeed % 3 + 1);
}
let observer: ResizeObserver | undefined;
onMounted(() => {
  window.addEventListener('resize', layout);
  window.addEventListener('keydown', key);
  observer = new ResizeObserver(layout);
  observer.observe(document.documentElement);
});
onBeforeUnmount(() => { window.removeEventListener('resize', layout); window.removeEventListener('keydown', key); observer?.disconnect(); });
</script>

<template>
  <div class="ew-screen veil" role="dialog" aria-label="Battle Menu" @click.self="actions.resume()">
    <MenuPanel class="dialog" :style="{ transform: `scale(${scale})` }">
      <div class="kind">Paused</div>
      <h2 class="name ew-ink">Battle Menu</h2>
      <span class="rule" />
      <button type="button" class="ew-btn ew-b3 choice" @click="actions.resume()">Resume</button>
      <div class="speed ew-board">
        <span class="speed-k">Speed</span>
        <button v-for="n in 3" :key="n" type="button" class="rate" :class="{ on: ui.battleSpeed === n }"
          :aria-pressed="ui.battleSpeed === n" @click="actions.setSpeed(n)">× {{ n }}</button>
      </div>
      <button type="button" class="ew-btn ew-b1 choice" @click="actions.giveUp()">Give Up</button>
    </MenuPanel>
  </div>
</template>

<style scoped>
.veil {
  position: fixed; inset: 0; z-index: 6; display: grid; place-items: center; background: rgba(0, 0, 0, 0.6);
  font-family: 'Libre Caslon Text', 'Book Antiqua', Palatino, Georgia, serif; color: #e6dcc4; line-height: normal;
}
.dialog { width: 640px; padding: 26px 36px 34px; display: flex; flex-direction: column; align-items: center; gap: 22px; }
.kind { font-family: Cinzel, 'Libre Caslon Text', Georgia, serif; font-weight: 800; font-size: 19px; letter-spacing: 4px; text-transform: uppercase; color: #b9b2a2; }
.name { margin: -18px 0 0; font-family: Cinzel, 'Libre Caslon Text', Georgia, serif; font-weight: 800; font-size: 46px; letter-spacing: 1.5px; line-height: 1.15; color: #fff; }
.rule { align-self: stretch; height: 4px; margin: -8px 0 8px; background: linear-gradient(90deg, transparent, #8f959a 30%, #8f959a 70%, transparent); box-shadow: 0 2px 0 #07080a; }
.choice { width: 340px; }
.speed { width: 400px; box-sizing: border-box; padding: 10px 14px 10px 20px; display: flex; align-items: center; gap: 12px; }
.speed-k { flex: 1; font-family: Cinzel, 'Libre Caslon Text', Georgia, serif; font-weight: 800; font-size: 21px; letter-spacing: 2px; text-transform: uppercase; color: #b9b2a2; }
.ew-screen button.rate { width: 82px; height: 40px; font-size: 22px; font-weight: 700; color: #7d7768; background: #1c1f22; box-shadow: 0 0 0 2px #4a4f54; }
.ew-screen button.rate:hover { color: #e6dcc4; background: #1c1f22; }
.ew-screen button.rate.on { color: #1c140a; background: #ffe08a; box-shadow: 0 0 0 2px #8f959a; }
</style>
