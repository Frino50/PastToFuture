<script setup lang="ts">
// Succès (worldmap_achievement_mc, WorldMapAchievement.as) d'après la maquette
// art/maquettes/ecrans/Achievement.dc.html : les dix médailles en deux rangées de cinq, chacune
// dans un engrenage sur un disque jaune, avec l'illustration HD du jeu (icon_achievement,
// ui/achievements/<rang>-<nom>.avif).
// Comme dans l'original, toute médaille se choisit, obtenue ou non : la barre du bas donne son
// nom, sa condition et sa récompense. Non obtenue : fond noir et cadenas.
import { computed, ref } from 'vue';
import { ACHIEVEMENTS, type Save } from '../../game/save';
import GearFrame from '../common/GearFrame.vue';
import MenuIcon from '../common/MenuIcon.vue';
import MenuPanel from '../common/MenuPanel.vue';
import MenuScreen, { type DecorGear } from '../common/MenuScreen.vue';
import { UI } from '../common/menuData';

const props = defineProps<{ save: Save }>();
const emit = defineEmits<{ close: [] }>();

const DECOR: DecorGear[] = [
  { turn: 'cw', right: -150, top: 60, size: 400, light: 0.6 },
  { turn: 'ccw', right: 214, top: -40, size: 190, light: 0.5 },
  { turn: 'ccw', left: 90, bottom: -130, size: 300, light: 0.65 },
  { turn: 'cw', left: -70, top: 210, size: 170, light: 0.5 },
  { turn: 'cw', left: 640, bottom: -70, size: 130, light: 0.5 },
];
const GOLD = 'radial-gradient(circle at 50% 35%, #ffe04a 0%, #ffe04a 40%, #e0a80f 41%, #e0a80f 100%)';
const DARK = 'radial-gradient(circle at 50% 35%, #1c1f22 0%, #1c1f22 40%, #0b0908 41%, #0b0908 100%)';

/** médaille choisie (1..10), 0 si aucune */
const sel = ref(0);
const medals = ACHIEVEMENTS.map((a, k) => ({
  n: k + 1, name: a.name, got: props.save.achievement(k + 1) > 0, image: `${UI}/achievements/${String(k + 1).padStart(2, '0')}-${a.name.toLowerCase().replace(/[^a-z0-9]+/g, '-')}.avif`,
}));
const info = computed(() => {
  const a = ACHIEVEMENTS[sel.value - 1];
  if (!a) return '';
  // le succès n° 5 rappelle le nombre d'unités déjà tuées
  const kills = sel.value === 5 ? ` (kills ${props.save.totalKill})` : '';
  return `${a.name} - ${a.desc}${kills}. Reward : ${a.reward.trim()}`;
});
</script>

<template>
  <MenuScreen title="Achievement" :decor="DECOR" :bar-width="1340">
    <div class="center">
      <MenuPanel class="medals">
        <button v-for="m in medals" :key="m.n" type="button" class="medal"
          :aria-label="m.got ? m.name : `${m.name}, locked`" @click="sel = m.n">
          <GearFrame class="fill" :ground="m.got ? GOLD : DARK" :look="sel === m.n ? 'selected' : m.got ? 'normal' : 'off'">
            <img v-if="m.got" class="pic" :src="m.image" alt="" draggable="false" />
            <MenuIcon v-else :size="34" />
          </GearFrame>
        </button>
      </MenuPanel>
    </div>

    <template #bar>
      <div class="info ew-ink">{{ info }}</div>
      <button type="button" class="ew-btn ew-b4 back" @click="emit('close')">Back</button>
    </template>
  </MenuScreen>
</template>

<style scoped>
.fill { width: 100%; height: 100%; }
.center { flex-grow: 1; min-width: 0; display: flex; justify-content: center; }
.medals {
  width: 1340px; padding: 0 60px;
  display: grid; grid-template-columns: repeat(5, minmax(0, 1fr)); align-content: center; row-gap: 40px;
}
.medal { position: relative; justify-self: center; width: 176px; height: 176px; }
.pic { position: absolute; inset: 0; width: 100%; height: 100%; user-select: none; }
.info { font-size: 20px; font-weight: 700; color: #e6dcc4; min-width: 0; }
.back { flex: none; width: 280px; }
</style>
