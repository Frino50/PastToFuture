<script setup lang="ts">
// Choix d'un niveau dans une zone (worldmap_area_confirm_mc, WorldMapAreaConfirm.as) : rang et
// titre du niveau, difficulté, description du jeu, conditions de victoire et de défaite, puis
// Back et Start (le Non et le Oui de l'original). Ouvert par-dessus l'écran de la zone, assombri.
// Le titre du jeu (« Level 1 - The Stirge Pass ») est séparé en rang et nom ; la difficulté est la
// dernière ligne de la description (« Difficulty: Easy »), affichée à part avec cinq losanges.
// Échap ou un clic à côté du panneau : Back.
import { computed } from 'vue';
import type { LevelInfo } from '../store';
import Board from '../common/Board.vue';
import Dialog from '../common/Dialog.vue';
import Heading from '../common/Heading.vue';
import Medallion from '../common/Medallion.vue';
import MenuButton from '../common/MenuButton.vue';
import { portraitOf } from '../common/menuData';
import { useKeydown } from '../common/useScene';

const props = defineProps<{ level: LevelInfo }>();

useKeydown((e) => { if (e.key === 'Escape') props.level.close(); });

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
  <Dialog :label="level.title" :width="1040" padding="26px 36px 30px" :gap="20" @close="level.close()">
    <Heading :title="view.name" rule="left">
      <template #kicker><span class="kind">{{ view.kind }}<span v-if="level.cleared" class="cleared">Clear !</span></span></template>
      <template #aside>
        <div v-if="view.grade" class="grade" :aria-label="`Difficulty: ${view.grade}`">
          <span class="grade-label">Difficulty</span>
          <span class="pips"><span v-for="n in 5" :key="n" class="pip" :style="{ background: n <= view.rank ? view.color : '#1c1f22' }" /></span>
          <span class="grade-name" :style="{ color: view.color }">{{ view.grade }}</span>
        </div>
      </template>
    </Heading>
    <p class="desc">{{ view.text }}</p>
    <div class="brief">
      <!-- boss du niveau : son médaillon et son nom -->
      <Board v-if="level.boss" class="boss">
        <Medallion class="boss-pic" :size="104" round ring="red" :layers="[portraitOf(level.boss.id)?.bg, portraitOf(level.boss.id)?.fg]" />
        <span class="boss-k">Boss</span>
        <span class="boss-name">{{ level.boss.name }}</span>
      </Board>
      <Board class="goals">
        <span class="goal-k victory">Victory</span><span class="goal-v">{{ level.target }}</span>
        <span class="goal-k defeat">Defeat</span><span class="goal-v">Hero Killed.</span>
      </Board>
    </div>
    <div class="buttons">
      <MenuButton :variant="1" :width="300" @click="level.close()">Back</MenuButton>
      <MenuButton :variant="3" :width="300" @click="level.start()">Start</MenuButton>
    </div>
  </Dialog>
</template>

<style scoped>
/* rang du niveau, et « Clear ! » à côté s'il est déjà gagné */
.kind { display: flex; align-items: center; gap: 16px; min-height: 24px; }
.cleared { padding: 2px 12px; background: #08090a; box-shadow: 0 0 0 2px #8f959a, 0 0 0 5px #07080a; font-size: 15px; letter-spacing: 2px; color: #ffe08a; }
.grade { flex: none; display: flex; flex-direction: column; align-items: flex-end; gap: 7px; padding-bottom: 6px; }
.grade-label { font-size: 14px; font-weight: 700; letter-spacing: 2.5px; text-transform: uppercase; color: #b9b2a2; }
.pips { display: flex; gap: 12px; padding: 4px 6px; }
/* losanges, comme les marques des unités dans la formation */
.pip { width: 18px; height: 18px; box-sizing: border-box; transform: rotate(45deg); border: 3px solid #140a04; box-shadow: 0 0 0 1px #8f959a; }
.grade-name { font-size: 22px; font-weight: 700; line-height: 1; }
.desc { margin: 0; min-height: 132px; font-size: 22px; line-height: 1.5; font-weight: 700; color: #e6dcc4; }
.brief { display: flex; align-items: stretch; gap: 26px; margin: 0 9px; }
.boss { flex: none; width: 190px; padding: 14px 12px; display: flex; flex-direction: column; align-items: center; justify-content: center; gap: 4px; text-align: center; }
.boss-pic { margin-bottom: 6px; }
.boss-k { font-size: 14px; font-weight: 700; letter-spacing: 2.5px; text-transform: uppercase; color: #ff5a44; }
.boss-name { font-size: 21px; font-weight: 700; line-height: 1.15; color: #fff; }
.goals { flex: 1; margin: 0; padding: 16px 24px; display: grid; grid-template-columns: auto 1fr; align-items: baseline; column-gap: 28px; row-gap: 10px; }
.goal-k { font-family: Cinzel, 'Libre Caslon Text', Georgia, serif; font-weight: 800; font-size: 21px; letter-spacing: 2px; text-transform: uppercase; }
.victory { color: #ffe04a; }
.defeat { color: #ff5a44; }
.goal-v { font-size: 23px; font-weight: 700; color: #fff; }
.buttons { display: flex; justify-content: space-between; padding: 0 9px; margin-top: 4px; }
</style>
