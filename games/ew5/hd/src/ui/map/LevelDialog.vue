<script setup lang="ts">
// Choix d'un niveau dans une zone (worldmap_area_confirm_mc, WorldMapAreaConfirm.as) : rang et
// titre du niveau, difficulté, description du jeu, conditions de victoire et de défaite, puis
// Back et Start (le Non et le Oui de l'original). Ouvert par-dessus l'écran de la zone, assombri.
// Le titre du jeu (« Level 1 - The Stirge Pass ») est séparé en rang et nom ; la difficulté est la
// dernière ligne de la description (« Difficulty: Easy »), affichée à part avec cinq losanges.
// Dessiné pour 1920 × 824 comme les autres écrans, mis à l'échelle de la fenêtre.
import { computed, onBeforeUnmount, onMounted, ref } from 'vue';
import type { LevelInfo } from '../store';
import MenuPanel from '../common/MenuPanel.vue';
import { portraitOf } from '../common/menuData';
import '../common/menu.css';

const props = defineProps<{ level: LevelInfo }>();

const W = 1920, H = 824;
const scale = ref(1);
function layout() { scale.value = Math.min(window.innerWidth / W, window.innerHeight / H); }
layout();
function key(e: KeyboardEvent) { if (e.key === 'Escape') props.level.close(); }
let observer: ResizeObserver | undefined;
onMounted(() => {
  window.addEventListener('resize', layout);
  window.addEventListener('keydown', key);
  observer = new ResizeObserver(layout);
  observer.observe(document.documentElement);
});
onBeforeUnmount(() => { window.removeEventListener('resize', layout); window.removeEventListener('keydown', key); observer?.disconnect(); });

/** Les cinq difficultés du jeu, de la plus facile à la plus dure, et leur couleur. */
const GRADES: Record<string, { rank: number; color: string }> = {
  'Easy': { rank: 1, color: '#8fe07f' },
  'Medium': { rank: 2, color: '#ffe08a' },
  'Hard': { rank: 3, color: '#ffab4a' },
  'Very Hard': { rank: 4, color: '#ff7a5c' },
  'Extremely Hard': { rank: 5, color: '#e0457a' },
};
const view = computed(() => {
  const [kind, ...name] = props.level.title.split(' - ');
  const [text, grade = ''] = props.level.desc.split(/\s*\n?Difficulty:\s*/);
  return { kind: name.length ? kind : '', name: name.length ? name.join(' - ') : kind, text: text.trim(), grade: grade.trim(), ...(GRADES[grade.trim()] ?? { rank: 0, color: '#e6dcc4' }) };
});
</script>

<template>
  <div class="ew-screen veil" role="dialog" :aria-label="level.title" @click.self="level.close()">
    <MenuPanel class="dialog" :style="{ transform: `scale(${scale})` }">
      <div class="head">
        <div class="titles">
          <div class="kind">{{ view.kind }}<span v-if="level.cleared" class="cleared">Clear !</span></div>
          <h2 class="name ew-ink">{{ view.name }}</h2>
        </div>
        <div v-if="view.grade" class="grade" :aria-label="`Difficulty: ${view.grade}`">
          <span class="grade-label">Difficulty</span>
          <span class="pips"><span v-for="n in 5" :key="n" class="pip" :style="{ background: n <= view.rank ? view.color : '#1c1f22' }" /></span>
          <span class="grade-name" :style="{ color: view.color }">{{ view.grade }}</span>
        </div>
      </div>
      <span class="rule" />
      <p class="desc">{{ view.text }}</p>
      <div class="brief">
        <!-- boss du niveau : son médaillon et son nom -->
        <div v-if="level.boss" class="boss ew-board">
          <span class="boss-pic"><template v-if="portraitOf(level.boss.id)"><img :src="portraitOf(level.boss.id)!.bg" alt="" draggable="false" /><img :src="portraitOf(level.boss.id)!.fg" alt="" draggable="false" /></template></span>
          <span class="boss-k">Boss</span>
          <span class="boss-name">{{ level.boss.name }}</span>
        </div>
        <div class="goals ew-board">
          <span class="goal-k victory">Victory</span><span class="goal-v">{{ level.target }}</span>
          <span class="goal-k defeat">Defeat</span><span class="goal-v">Hero Killed.</span>
        </div>
      </div>
      <div class="buttons">
        <button type="button" class="ew-btn ew-b1 choice" @click="level.close()">Back</button>
        <button type="button" class="ew-btn ew-b3 choice" @click="level.start()">Start</button>
      </div>
    </MenuPanel>
  </div>
</template>

<style scoped>
.veil {
  position: fixed; inset: 0; z-index: 6; display: grid; place-items: center; background: rgba(0, 0, 0, 0.6);
  font-family: 'Libre Caslon Text', 'Book Antiqua', Palatino, Georgia, serif; color: #e6dcc4; line-height: normal;
}
.dialog { width: 1040px; padding: 26px 36px 30px; display: flex; flex-direction: column; gap: 20px; }
.head { display: flex; align-items: flex-end; justify-content: space-between; gap: 30px; }
.titles { min-width: 0; }
.kind {
  display: flex; align-items: center; gap: 16px; min-height: 24px;
  font-family: Cinzel, 'Libre Caslon Text', Georgia, serif; font-weight: 800; font-size: 19px; letter-spacing: 4px; text-transform: uppercase; color: #b9b2a2;
}
.cleared { padding: 2px 12px; background: #08090a; box-shadow: 0 0 0 2px #8f959a, 0 0 0 5px #07080a; font-size: 15px; letter-spacing: 2px; color: #ffe08a; }
.name {
  margin: 4px 0 0; font-family: Cinzel, 'Libre Caslon Text', Georgia, serif; font-weight: 800; font-size: 46px;
  letter-spacing: 1.5px; line-height: 1.15; color: #fff;
}
.grade { flex: none; display: flex; flex-direction: column; align-items: flex-end; gap: 7px; padding-bottom: 6px; }
.grade-label { font-size: 14px; font-weight: 700; letter-spacing: 2.5px; text-transform: uppercase; color: #b9b2a2; }
.pips { display: flex; gap: 12px; padding: 4px 6px; }
/* losanges, comme les marques des unités dans la formation */
.pip { width: 18px; height: 18px; box-sizing: border-box; transform: rotate(45deg); border: 3px solid #140a04; box-shadow: 0 0 0 1px #8f959a; }
.grade-name { font-size: 22px; font-weight: 700; line-height: 1; }
.rule { display: block; height: 4px; margin-top: -8px; background: linear-gradient(90deg, #8f959a, #8f959a 40%, transparent); box-shadow: 0 2px 0 #07080a; }
.desc { margin: 0; min-height: 132px; font-size: 22px; line-height: 1.5; font-weight: 700; color: #e6dcc4; }
.brief { display: flex; align-items: stretch; gap: 26px; margin: 0 9px; }
.boss { flex: none; width: 190px; padding: 14px 12px; display: flex; flex-direction: column; align-items: center; justify-content: center; gap: 4px; text-align: center; }
.boss-pic { position: relative; width: 104px; height: 104px; margin-bottom: 6px; border-radius: 50%; overflow: hidden; background: #08090a; box-shadow: 0 0 0 3px #07080a, 0 0 0 7px #ff5a44, 0 0 0 10px #07080a; }
.boss-pic img { position: absolute; inset: 0; width: 100%; height: 100%; user-select: none; }
.boss-k { font-size: 14px; font-weight: 700; letter-spacing: 2.5px; text-transform: uppercase; color: #ff5a44; }
.boss-name { font-size: 21px; font-weight: 700; line-height: 1.15; color: #fff; }
.goals { flex: 1; margin: 0; padding: 16px 24px; display: grid; grid-template-columns: auto 1fr; align-items: baseline; column-gap: 28px; row-gap: 10px; }
.goal-k { font-family: Cinzel, 'Libre Caslon Text', Georgia, serif; font-weight: 800; font-size: 21px; letter-spacing: 2px; text-transform: uppercase; }
.victory { color: #ffe04a; }
.defeat { color: #ff5a44; }
.goal-v { font-size: 23px; font-weight: 700; color: #fff; }
.buttons { display: flex; justify-content: space-between; padding: 0 9px; margin-top: 4px; }
.choice { width: 300px; }
</style>
