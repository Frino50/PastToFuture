<script setup lang="ts">
// Résultats d'une bataille (battle_result_mc, BattleResult.as) : victoire ou défaite, expérience
// gagnée (niveau terminé + ennemis vaincus, donnée au héros et à chaque unité équipée), puis les
// récompenses : unité débloquée et accessoire, avec leur image. Close revient à la carte.
// Entrée ou Échap : Close.
import { computed } from 'vue';
import type { ResultInfo } from '../store';
import Board from '../common/Board.vue';
import Dialog from '../common/Dialog.vue';
import Heading from '../common/Heading.vue';
import Medallion from '../common/Medallion.vue';
import MenuButton from '../common/MenuButton.vue';
import { ITEM_BG, itemImage, portraitOf } from '../common/menuData';
import { useKeydown } from '../common/useScene';

const props = defineProps<{ result: ResultInfo }>();

useKeydown((e) => { if (!e.repeat && (e.key === 'Enter' || e.key === 'Escape')) props.result.close(); });

const unit = computed(() => (props.result.unitId ? portraitOf(props.result.unitId) : null));
</script>

<template>
  <Dialog label="Result" :width="1040" padding="26px 36px 30px" :gap="22" center>
    <Heading center kicker="Result" :title="result.win ? 'Victory' : 'Defeat'" :size="58" :tracking="3"
      :color="result.win ? '#ffe04a' : '#ff5a44'" rule="center" :rule-gap="14" />
    <div class="cols">
      <section class="block">
        <h3 class="head">Battle Experience</h3>
        <Board class="exp">
          <span class="k">Stage Clear</span><span class="v">{{ result.exp }}</span>
          <span class="k">Enemy Defeat</span><span class="v">{{ result.bonus }}</span>
          <span class="sep" />
          <span class="k total">Total</span><span class="v total">{{ result.exp + result.bonus }}</span>
        </Board>
      </section>
      <section class="block">
        <h3 class="head">Reward</h3>
        <Board class="rewards">
          <div v-if="result.unitName" class="reward">
            <Medallion class="pic" :size="70" :layers="[unit?.bg, unit?.fg]" />
            <span class="what"><span class="label">New unit</span><span class="title">{{ result.unitName }}</span></span>
          </div>
          <div v-if="result.itemName" class="reward">
            <Medallion class="pic" :size="70" :layers="[ITEM_BG, result.itemId ? itemImage(result.itemId) : null]" />
            <span class="what"><span class="label">Accessory</span><span class="title">{{ result.itemName }}</span></span>
          </div>
          <div v-if="!result.unitName && !result.itemName" class="none">None</div>
        </Board>
      </section>
    </div>
    <MenuButton class="close" :variant="3" :width="300" @click="result.close()">Close</MenuButton>
  </Dialog>
</template>

<style scoped>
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
.pic { flex: none; }
.what { display: flex; flex-direction: column; gap: 2px; min-width: 0; }
.label { font-size: 14px; font-weight: 700; letter-spacing: 2.5px; text-transform: uppercase; color: #8fe07f; }
.title { font-size: 24px; font-weight: 700; color: #fff; }
.none { text-align: center; font-size: 23px; font-weight: 700; color: #7d7768; }
.close { margin-top: 4px; }
</style>
