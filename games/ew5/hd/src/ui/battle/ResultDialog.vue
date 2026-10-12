<script setup lang="ts">
// Résultats d'une bataille (battle_result_mc, BattleResult.as) : victoire ou défaite, expérience
// gagnée (niveau terminé + ennemis vaincus, donnée au héros et à chaque unité équipée), puis les
// récompenses : unité débloquée et accessoire, avec leur image. Close revient à la carte.
// Dessiné pour 1920 × 824 comme les autres écrans, mis à l'échelle de la fenêtre.
import { computed, onBeforeUnmount, onMounted, ref } from 'vue';
import type { ResultInfo } from '../store';
import MenuPanel from '../common/MenuPanel.vue';
import { ITEM_BG, itemImage, portraitOf } from '../common/menuData';
import '../common/menu.css';

const props = defineProps<{ result: ResultInfo }>();

const W = 1920, H = 824;
const scale = ref(1);
function layout() { scale.value = Math.min(window.innerWidth / W, window.innerHeight / H); }
layout();
function key(e: KeyboardEvent) { if (!e.repeat && (e.key === 'Enter' || e.key === 'Escape')) props.result.close(); }
let observer: ResizeObserver | undefined;
onMounted(() => {
  window.addEventListener('resize', layout);
  window.addEventListener('keydown', key);
  observer = new ResizeObserver(layout);
  observer.observe(document.documentElement);
});
onBeforeUnmount(() => { window.removeEventListener('resize', layout); window.removeEventListener('keydown', key); observer?.disconnect(); });

const unit = computed(() => (props.result.unitId ? portraitOf(props.result.unitId) : null));
</script>

<template>
  <div class="ew-screen veil" role="dialog" aria-label="Result">
    <MenuPanel class="dialog" :style="{ transform: `scale(${scale})` }">
      <div class="kind">Result</div>
      <h2 class="name ew-ink" :class="result.win ? 'win' : 'lose'">{{ result.win ? 'Victory' : 'Defeat' }}</h2>
      <span class="rule" />
      <div class="cols">
        <section class="block">
          <h3 class="head">Battle Experience</h3>
          <div class="exp ew-board">
            <span class="k">Stage Clear</span><span class="v">{{ result.exp }}</span>
            <span class="k">Enemy Defeat</span><span class="v">{{ result.bonus }}</span>
            <span class="sep" />
            <span class="k total">Total</span><span class="v total">{{ result.exp + result.bonus }}</span>
          </div>
        </section>
        <section class="block">
          <h3 class="head">Reward</h3>
          <div class="rewards ew-board">
            <div v-if="result.unitName" class="reward">
              <span class="pic"><template v-if="unit"><img :src="unit.bg" alt="" draggable="false" /><img :src="unit.fg" alt="" draggable="false" /></template></span>
              <span class="what"><span class="label">New unit</span><span class="title">{{ result.unitName }}</span></span>
            </div>
            <div v-if="result.itemName" class="reward">
              <span class="pic"><img :src="ITEM_BG" alt="" draggable="false" /><img v-if="result.itemId" :src="itemImage(result.itemId)" alt="" draggable="false" /></span>
              <span class="what"><span class="label">Accessory</span><span class="title">{{ result.itemName }}</span></span>
            </div>
            <div v-if="!result.unitName && !result.itemName" class="none">None</div>
          </div>
        </section>
      </div>
      <button type="button" class="ew-btn ew-b3 choice" @click="result.close()">Close</button>
    </MenuPanel>
  </div>
</template>

<style scoped>
.veil {
  position: fixed; inset: 0; z-index: 6; display: grid; place-items: center; background: rgba(0, 0, 0, 0.6);
  font-family: 'Libre Caslon Text', 'Book Antiqua', Palatino, Georgia, serif; color: #e6dcc4; line-height: normal;
}
.dialog { width: 1040px; padding: 26px 36px 30px; display: flex; flex-direction: column; align-items: center; gap: 22px; }
.kind { font-family: Cinzel, 'Libre Caslon Text', Georgia, serif; font-weight: 800; font-size: 19px; letter-spacing: 4px; text-transform: uppercase; color: #b9b2a2; }
.name { margin: -18px 0 0; font-family: Cinzel, 'Libre Caslon Text', Georgia, serif; font-weight: 800; font-size: 58px; letter-spacing: 3px; line-height: 1.15; }
.win { color: #ffe04a; }
.lose { color: #ff5a44; }
.rule { align-self: stretch; height: 4px; margin: -8px 0 0; background: linear-gradient(90deg, transparent, #8f959a 30%, #8f959a 70%, transparent); box-shadow: 0 2px 0 #07080a; }
.cols { align-self: stretch; display: grid; grid-template-columns: 1fr 1fr; gap: 40px; padding: 0 9px; }
.block { display: flex; flex-direction: column; gap: 16px; min-width: 0; }
.head { margin: 0; font-family: Cinzel, 'Libre Caslon Text', Georgia, serif; font-weight: 800; font-size: 21px; letter-spacing: 2px; text-transform: uppercase; color: #b9b2a2; }
.exp, .rewards { flex: 1; min-height: 190px; box-sizing: border-box; padding: 18px 24px; }
.exp { display: grid; grid-template-columns: 1fr auto; align-content: center; align-items: baseline; row-gap: 12px; }
.k { font-size: 23px; font-weight: 700; color: #e6dcc4; }
.v { font-size: 26px; font-weight: 700; color: #fff; text-align: right; font-variant-numeric: tabular-nums; }
.sep { grid-column: 1 / -1; height: 3px; margin: 6px 0 2px; background: #4a4f54; }
.k.total { font-family: Cinzel, 'Libre Caslon Text', Georgia, serif; font-weight: 800; font-size: 21px; letter-spacing: 2px; text-transform: uppercase; color: #ffe08a; }
.v.total { font-size: 32px; color: #ffe08a; }
.rewards { display: flex; flex-direction: column; justify-content: center; gap: 16px; }
.reward { display: flex; align-items: center; gap: 18px; }
.pic { position: relative; flex: none; width: 70px; height: 70px; }
.pic img { position: absolute; inset: 0; width: 100%; height: 100%; }
.what { display: flex; flex-direction: column; gap: 2px; min-width: 0; }
.label { font-size: 14px; font-weight: 700; letter-spacing: 2.5px; text-transform: uppercase; color: #8fe07f; }
.title { font-size: 24px; font-weight: 700; color: #fff; }
.none { text-align: center; font-size: 23px; font-weight: 700; color: #7d7768; }
.choice { width: 300px; margin-top: 4px; }
</style>
