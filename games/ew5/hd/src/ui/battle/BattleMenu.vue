<script setup lang="ts">
// Menu de bataille (battle_menu_mc, BattleMenu.as) : la bataille est en pause derrière, assombrie.
// Resume, la vitesse (× 1, × 2 ou × 3 ; la touche M passe à la suivante) et Give Up, qui affiche les résultats comme
// une défaite. Échap, P ou un clic à côté du panneau reprennent la bataille.
import type { BattleMenuActions } from '../store';
import { ui } from '../store';
import Board from '../common/Board.vue';
import Dialog from '../common/Dialog.vue';
import Heading from '../common/Heading.vue';
import MenuButton from '../common/MenuButton.vue';
import { useKeydown } from '../common/useScene';

const props = defineProps<{ actions: BattleMenuActions }>();

useKeydown((e) => {
  if (e.repeat) return;
  if (e.code === 'Escape' || e.code === 'KeyP') props.actions.resume();
  else if (e.code === 'KeyM') props.actions.setSpeed(ui.battleSpeed % 3 + 1);
});
</script>

<template>
  <Dialog label="Battle Menu" :width="640" padding="26px 36px 34px" :gap="22" center @close="actions.resume()">
    <Heading class="heading" center kicker="Paused" title="Battle Menu" rule="center" :rule-gap="14" />
    <MenuButton :variant="3" :width="340" @click="actions.resume()">Resume</MenuButton>
    <Board class="speed">
      <span class="speed-k">Speed</span>
      <button v-for="n in 3" :key="n" type="button" class="rate" :class="{ on: ui.battleSpeed === n }"
        :aria-pressed="ui.battleSpeed === n" @click="actions.setSpeed(n)">× {{ n }}</button>
    </Board>
    <MenuButton :variant="1" :width="340" @click="actions.giveUp()">Give Up</MenuButton>
  </Dialog>
</template>

<style scoped>
.heading { margin-bottom: 8px; }
.speed { width: 400px; box-sizing: border-box; padding: 10px 14px 10px 20px; display: flex; align-items: center; gap: 12px; }
.speed-k { flex: 1; font-family: Cinzel, 'Libre Caslon Text', Georgia, serif; font-weight: 800; font-size: 21px; letter-spacing: 2px; text-transform: uppercase; color: #b9b2a2; }
.ew-screen button.rate { width: 82px; height: 40px; font-size: 22px; font-weight: 700; color: #7d7768; background: #1c1f22; box-shadow: 0 0 0 2px #4a4f54; }
.ew-screen button.rate:hover { color: #e6dcc4; background: #1c1f22; }
.ew-screen button.rate.on { color: #1c140a; background: #ffe08a; box-shadow: 0 0 0 2px #8f959a; }
</style>
