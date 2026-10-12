<script setup lang="ts">
// Options (worldmap_option_mc, WorldMapOption.as) d'après la maquette
// art/maquettes/ecrans/Options.dc.html : les quatre réglages de l'original, chaque valeur sur une
// plaque parchemin ; la valeur active a un halo doré, les autres sont assombries.
// Comme l'original : le volume change tout de suite (applyVolumes), et Back enregistre.
import { computed, ref } from 'vue';
import type { Save } from '../../game/save';
import MenuPanel from '../common/MenuPanel.vue';
import MenuScreen, { type DecorGear } from '../common/MenuScreen.vue';

const props = defineProps<{ save: Save; applyVolumes: () => void }>();
const emit = defineEmits<{ close: [] }>();

const DECOR: DecorGear[] = [
  { turn: 'cw', right: -130, bottom: -120, size: 420, light: 0.6 },
  { turn: 'ccw', right: 270, bottom: -90, size: 190, light: 0.5 },
  { turn: 'ccw', left: 70, top: -110, size: 290, light: 0.7 },
  { turn: 'cw', left: -60, top: 380, size: 190, light: 0.55 },
  { turn: 'cw', left: 330, top: 150, size: 130, light: 0.5 },
];
const VOLUME = ['Off', 'Low', 'Medium', 'High'], SWITCH = ['Off', 'On'];
const ON = 'drop-shadow(0 0 4px #ffd24a) drop-shadow(0 0 7px #ffb000)', OFF = 'brightness(0.55)';

/** la sauvegarde n'est pas observée par Vue : compteur incrémenté à chaque changement */
const rev = ref(0);
const { save } = props;
const rows = computed(() => {
  void rev.value;
  return [
    // bgm_volume et se_volume : 0 (off) à 3 (high)
    { label: 'Sound BGM', choices: VOLUME, value: save.data.bgmVolume, set: (v: number) => { save.data.bgmVolume = v; props.applyVolumes(); } },
    { label: 'Sound FX', choices: VOLUME, value: save.data.seVolume, set: (v: number) => { save.data.seVolume = v; props.applyVolumes(); } },
    // opt_show_blood, opt_show_health_bar
    { label: 'Blood and Gore', choices: SWITCH, value: save.showBlood ? 1 : 0, set: (v: number) => { save.showBlood = v > 0; } },
    { label: 'Health Bar', choices: SWITCH, value: save.showHealthBar ? 1 : 0, set: (v: number) => { save.showHealthBar = v > 0; } },
  ];
});
function pick(row: { set: (v: number) => void }, v: number) { row.set(v); rev.value++; }
function back() { save.write(); emit('close'); }
</script>

<template>
  <MenuScreen title="Options" :title-width="520" :decor="DECOR" :bar-width="520">
    <div class="center">
      <MenuPanel class="settings">
        <div v-for="(r, i) in rows" :key="r.label" class="line" role="group" :aria-label="r.label">
          <div class="label ew-ink">{{ r.label }}</div>
          <div class="choices">
            <button v-for="(name, j) in r.choices" :key="name" type="button" class="ew-btn choice" :class="`ew-b${(i + j) % 4 + 1}`"
              :aria-pressed="r.value === j" :style="{ filter: r.value === j ? ON : OFF }" @click="pick(r, j)">{{ name }}</button>
          </div>
        </div>
      </MenuPanel>
    </div>

    <template #bar>
      <button type="button" class="ew-btn ew-b4 back" @click="back">Back</button>
    </template>
  </MenuScreen>
</template>

<style scoped>
.center { flex-grow: 1; min-width: 0; display: flex; justify-content: center; }
.settings { width: 1340px; padding: 0 50px; display: flex; flex-direction: column; justify-content: space-evenly; }
.line { display: flex; align-items: center; justify-content: space-between; gap: 30px; }
.label { font-size: 34px; font-weight: 700; color: #fff; }
.choices { display: flex; gap: 20px; width: 820px; }
.ew-screen button.choice { width: 190px; height: 58px; font-size: 23px; }
.back { width: 280px; margin: 0 auto; }
</style>
