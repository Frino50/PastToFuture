<script setup lang="ts">
// Options (worldmap_option_mc, WorldMapOption.as) d'après la maquette
// art/maquettes/ecrans/Options.dc.html : les quatre réglages de l'original, chaque valeur sur une
// plaque parchemin ; la valeur active a un halo doré, les autres sont assombries.
// Comme l'original : le volume change tout de suite (applyVolumes), et Back enregistre.
import { computed, ref } from 'vue';
import type { Save } from '../../game/save';
import MenuButton from '../common/MenuButton.vue';
import MenuScreen, { type DecorGear } from '../common/MenuScreen.vue';
import Panel from '../common/Panel.vue';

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
/** teintes des boutons en diagonale : 1, 2, 3, 4, 1… */
const variant = (n: number) => ((n % 4) + 1) as 1 | 2 | 3 | 4;
function pick(row: { set: (v: number) => void }, v: number) { row.set(v); rev.value++; }
function back() { save.write(); emit('close'); }
</script>

<template>
  <MenuScreen title="Options" :title-width="520" :decor="DECOR" :bar-width="520">
    <div class="center">
      <Panel class="settings">
        <div v-for="(r, i) in rows" :key="r.label" class="line" role="group" :aria-label="r.label">
          <div class="label ew-ink">{{ r.label }}</div>
          <div class="choices">
            <MenuButton v-for="(name, j) in r.choices" :key="name" :variant="variant(i + j)" :width="190" :height="58" :font-size="23"
              :aria-pressed="r.value === j" :style="{ filter: r.value === j ? ON : OFF }" @click="pick(r, j)">{{ name }}</MenuButton>
          </div>
        </div>
      </Panel>
    </div>

    <template #bar>
      <MenuButton class="back" :variant="4" :width="280" @click="back">Back</MenuButton>
    </template>
  </MenuScreen>
</template>

<style scoped>
.center { flex-grow: 1; min-width: 0; display: flex; justify-content: center; }
.settings { width: 1340px; padding: 0 50px; display: flex; flex-direction: column; justify-content: space-evenly; }
.line { display: flex; align-items: center; justify-content: space-between; gap: 30px; }
.label { font-size: 34px; font-weight: 700; color: #fff; }
.choices { display: flex; gap: 20px; width: 820px; }
.back { margin: 0 auto; }
</style>
