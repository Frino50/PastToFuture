<script setup lang="ts">
import { onMounted, ref } from 'vue';
import { audio } from 'flash-toolkit/runtime/audio';
import { InstancedRenderer } from 'flash-toolkit/runtime/renderer';
import { loadGameData } from '../game/gameData';
import { Save } from '../game/save';
import { FlashUi } from 'flash-toolkit/runtime/flash';
import PerfPanel from './PerfPanel.vue';
import { ScreenLayer } from './screen';
import { startApp } from './screens';
import { ui } from './store';

const canvas = ref<HTMLCanvasElement>();
const hudHost = ref<HTMLDivElement>();
const screenHost = ref<HTMLDivElement>();

onMounted(async () => {
  try {
    const [flash, data] = await Promise.all([FlashUi.load(), loadGameData(), audio.init()]);
    const renderer = new InstancedRenderer(canvas.value!);
    canvas.value!.style.display = 'none';
    const save = new Save(data);
    const screen = new ScreenLayer(screenHost.value!);
    ui.loading = false;
    startApp({ canvas: canvas.value!, renderer, flash, hudHost: hudHost.value!, screen, data, save });
  } catch (e) {
    console.error(e);
    ui.error = e instanceof Error ? e.message : String(e);
    ui.loading = false;
  }
});
</script>

<template>
  <canvas ref="canvas" class="game" />
  <div ref="hudHost" class="hud" />
  <div ref="screenHost" />
  <PerfPanel v-if="ui.showPerf" />
  <!-- chargement : pas d'écran à part (l'original n'en a pas), on bloque juste les clics -->
  <div v-if="ui.loading" class="busy" />
  <div v-if="ui.error" class="center-msg error">{{ ui.error }}</div>
</template>

<style scoped>
.game { position: fixed; inset: 0; width: 100vw; height: 100vh; display: block; touch-action: none; }
.hud { position: fixed; left: 0; top: 0; width: 0; height: 0; }
.center-msg {
  position: fixed; inset: 0; display: grid; place-items: center; pointer-events: none;
  font-size: 22px; color: var(--gold); text-shadow: 0 2px 4px #000;
}
.busy { position: fixed; inset: 0; z-index: 100; cursor: progress; }
.error { color: #ff8a7a; padding: 24px; text-align: center; }
</style>
