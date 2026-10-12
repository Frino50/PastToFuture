<script setup lang="ts">
import { ui } from '../store';
</script>

<template>
  <aside class="perf panel">
    <b>{{ ui.perf.fps.toFixed(0) }} i/s</b> · écran ~{{ ui.perf.refresh.toFixed(0) }} Hz · pire 5 % : {{ ui.perf.p95.toFixed(1) }} ms<br />
    CPU : {{ ui.perf.cpu.toFixed(2) }} ms/image (dont simu {{ ui.perf.sim.toFixed(2) }})<br />
    Unités : <b>{{ ui.perf.units }}</b> · pièces GPU : {{ ui.perf.pieces }} · 1 appel de dessin<br />
    Résolution : {{ (ui.perf.scale * 100).toFixed(0) }} %<br />
    Planches en mémoire : {{ ui.perf.cache.toFixed(0) }} Mo (limite 300)
    <div class="row">
      <label><input v-model="ui.smooth" type="checkbox" /> Animation lissée</label>
      <label><input v-model="ui.autoQuality" type="checkbox" /> Résolution auto</label>
    </div>
  </aside>
</template>

<style scoped>
.perf { position: fixed; top: 60px; left: 10px; padding: 8px 10px; font-size: 12px; line-height: 1.5; }
.row { display: flex; gap: 10px; margin-top: 4px; }
.row label { display: flex; gap: 4px; align-items: center; cursor: pointer; }
</style>
