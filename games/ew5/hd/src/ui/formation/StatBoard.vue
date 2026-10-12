<script setup lang="ts">
// Fiche de statistiques d'une unité sur plaque noire (Board) ; large : grande taille.
import Board from '../common/Board.vue';
import type { StatLine } from '../common/menuData';

defineProps<{ stats: StatLine[]; name?: string; large?: boolean }>();
</script>

<template>
  <Board class="board" :class="{ large }">
    <div v-if="name !== undefined" class="name">{{ name }}</div>
    <div v-for="s in stats" :key="s.k" class="line">
      <div class="k">{{ s.k }}</div>
      <div class="v">{{ s.v }}<span v-if="s.delta" class="delta" :class="{ neg: s.delta.startsWith('-') }"> {{ s.delta }}</span></div>
      <div class="k">{{ s.x }}</div>
    </div>
  </Board>
</template>

<style scoped>
.board { display: flex; flex-direction: column; gap: 9px; padding: 14px 16px; }
.line { display: grid; grid-template-columns: 128px 1fr auto; align-items: baseline; column-gap: 8px; }
.k { font-size: 17px; font-weight: 700; color: #e6dcc4; }
.v { font-size: 18px; font-weight: 700; color: #fff; }
.delta { color: #7ddc6a; }
.delta.neg { color: #ff7a5c; }
.large { gap: 11px; padding: 16px 20px; }
.large .line { grid-template-columns: 160px 1fr auto; }
.large .k { font-size: 20px; }
.large .v { font-size: 21px; }
.name { font-size: 25px; font-weight: 700; color: #fff; margin-bottom: 4px; }
</style>
