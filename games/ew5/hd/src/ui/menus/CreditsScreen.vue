<script setup lang="ts">
// Crédits (worldmap_credit_mc, WorldMapCredit.as) d'après la maquette
// art/maquettes/ecrans/Credits.dc.html : les neuf rôles du jeu d'origine sur deux colonnes, dans
// le tableau noir cerclé d'acier ; rôle en gris clair, nom en blanc plus grand dessous.
import Board from '../common/Board.vue';
import MenuButton from '../common/MenuButton.vue';
import MenuScreen, { type DecorGear } from '../common/MenuScreen.vue';
import Panel from '../common/Panel.vue';

const emit = defineEmits<{ close: [] }>();

const DECOR: DecorGear[] = [
  { turn: 'ccw', left: -140, bottom: -100, size: 400, light: 0.6 },
  { turn: 'cw', left: 150, top: 250, size: 180, light: 0.5 },
  { turn: 'cw', right: 40, top: -120, size: 300, light: 0.7 },
  { turn: 'ccw', right: 250, top: 120, size: 150, light: 0.5 },
  { turn: 'cw', right: -50, bottom: 150, size: 200, light: 0.55 },
];
/** Textes de l'écran d'origine (formes 3351 et 3352), orthographe comprise. */
const COLUMNS: [string, string][][] = [
  [['Lead Projects', 'Rudy Sudarto'], ['Programmer', 'Ferry Sugiarto'], ['Concept Artist', 'Juan Santoso'],
    ['Ilustrator', 'Abbey Tejo'], ['Animator', 'Agus Yunanto, Adam TNY, Ardi']],
  [['UI Artist', 'Banu Andaru'], ['BG Artist', 'Jotter Production'], ['Sound and Music', 'Symphony of Specters'],
    ['Story', 'Handy Yuspandi']],
];
</script>

<template>
  <MenuScreen title="Credits" :title-width="520" :decor="DECOR" :bar-width="520">
    <div class="center">
      <Panel class="sheet">
        <Board class="board">
          <div v-for="(col, c) in COLUMNS" :key="c" class="column">
            <div v-for="[role, name] in col" :key="role" class="entry">
              <div class="role">{{ role }}</div>
              <div class="name">{{ name }}</div>
            </div>
          </div>
        </Board>
      </Panel>
    </div>

    <template #bar>
      <MenuButton class="back" :variant="4" :width="280" @click="emit('close')">Back</MenuButton>
    </template>
  </MenuScreen>
</template>

<style scoped>
.center { flex-grow: 1; min-width: 0; display: flex; justify-content: center; }
.sheet { width: 1180px; padding: 16px; display: flex; }
.board {
  flex-grow: 1; display: grid; grid-template-columns: repeat(2, minmax(0, 1fr)); align-items: start; align-content: center;
  padding: 20px 40px;
}
.column { display: flex; flex-direction: column; gap: 26px; text-align: center; }
.entry { display: flex; flex-direction: column; gap: 4px; }
.role { font-size: 18px; font-weight: 700; color: #a9afb4; }
.name { font-size: 24px; font-weight: 700; color: #fff; }
.back { margin: 0 auto; }
</style>
