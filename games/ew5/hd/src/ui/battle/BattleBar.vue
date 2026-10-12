<script setup lang="ts">
// Barre de bataille (battle_mc, BattleSystem.as) : le héros et sa vie, les six groupes d'unités
// (délai de renfort, nombre en vie), les ordres de marche, les sorts de la dernière unité
// choisie, le mana et le menu. Mêmes règles que l'original : un clic choisit ou retire un
// groupe, « All » commande tout le monde, « Selected » les groupes choisis.
// Dessinée pour 1920 × 150 (px de la scène 1920 × 824), collée en bas et mise à l'échelle de la
// fenêtre (BAR_H, store.ts).
import { BAR_H, hud, type BattleHudActions } from '../store';
import Board from '../common/Board.vue';
import Medallion from '../common/Medallion.vue';
import MenuButton from '../common/MenuButton.vue';
import ProgressBar from '../common/ProgressBar.vue';
import { portraitOf, skillImage } from '../common/menuData';
import { useScene } from '../common/useScene';
import '../common/screen.css';

defineProps<{ actions: BattleHudActions }>();

const scene = useScene();
/** anneau d'un médaillon : rouge qui bat (héros en danger), or (choisi) ou acier */
const ring = (selected: boolean, danger = false) => (danger ? 'danger' : selected ? 'gold' : 'steel');
</script>

<template>
  <div class="ew-screen bar" :style="{ height: `${BAR_H * scene.s}px` }">
    <div class="row" :style="{ transform: `translateX(-50%) scale(${scene.s})` }">
      <!-- héros : touche 1 -->
      <button type="button" class="hero" :aria-pressed="hud.heroSelected" aria-label="Hero" @click="actions.toggle(-1)">
        <Medallion class="face" :size="104" round :ring="ring(hud.heroSelected, hud.danger)"
          :layers="[portraitOf(hud.heroId)?.bg, portraitOf(hud.heroId)?.fg]" />
        <span class="key">1</span>
        <ProgressBar class="life" look="life" :value="hud.heroHp" />
      </button>

      <!-- groupes d'unités : touches 2 à 7 -->
      <div class="slots">
        <button v-for="(s, n) in hud.slots" :key="n" type="button" class="slot" :aria-pressed="s.selected" :aria-label="s.name" :title="s.name" @click="actions.toggle(n)">
          <ProgressBar class="spawn" look="spawn" :value="s.spawn" />
          <Medallion class="face" :size="78" round :ring="ring(s.selected)" :layers="[portraitOf(s.id)?.bg, portraitOf(s.id)?.fg]" />
          <span class="key">{{ n + 2 }}</span>
          <span class="count">{{ s.count }}/{{ s.pop }}</span>
        </button>
      </div>

      <!-- ordres de marche -->
      <Board class="orders">
        <span class="who">All</span>
        <MenuButton :height="42" :font-size="16" title="Z" @click="actions.allRetreat()">◀◀ Retreat</MenuButton>
        <MenuButton :height="42" :font-size="16" title="X" @click="actions.allForward()">Advance ▶▶</MenuButton>
        <span class="who">Selected</span>
        <MenuButton :height="42" :font-size="16" title="B" :disabled="!hud.anySelected" @click="actions.selRetreat()">◀ Retreat</MenuButton>
        <MenuButton :height="42" :font-size="16" title="N" :disabled="!hud.anySelected" @click="actions.selForward()">Advance ▶</MenuButton>
      </Board>

      <!-- sorts de la dernière unité choisie -->
      <div class="spells">
        <template v-for="n in 4" :key="n">
          <button v-if="hud.spells[n - 1]" type="button" class="spell" :class="{ on: hud.spells[n - 1].selected, off: hud.mana < hud.spells[n - 1].cost }"
            :aria-pressed="hud.spells[n - 1].selected" :aria-label="hud.spells[n - 1].name" :title="hud.spells[n - 1].name" @click="actions.spell(n - 1)">
            <Medallion :layers="[skillImage(hud.spells[n - 1].id)?.bg, skillImage(hud.spells[n - 1].id)?.fg]" />
            <span class="cost">{{ hud.spells[n - 1].cost }}</span>
          </button>
          <span v-else class="spell empty" />
        </template>
      </div>

      <!-- mana et menu -->
      <div class="end">
        <div class="mana">
          <span class="mana-k">Mana</span>
          <ProgressBar look="mana" :value="hud.mana / hud.manaMax" />
          <span class="mana-v">{{ Math.floor(hud.mana) }}</span>
        </div>
        <MenuButton :variant="3" :height="46" :font-size="20" title="P" @click="actions.menu()">Menu</MenuButton>
      </div>
    </div>
  </div>
</template>

<style scoped>
.bar {
  position: fixed; left: 0; right: 0; bottom: 0; z-index: 2; box-sizing: border-box;
  background: url(/assets/ui/frames/steel-plate.svg) center / auto 100% #1c1f22;
  box-shadow: 0 -3px 0 #07080a, 0 -7px 0 #8f959a, 0 -10px 0 #07080a, 0 -16px 14px rgba(0, 0, 0, 0.55);
  user-select: none;
}
.row { position: absolute; left: 50%; bottom: 0; width: 1920px; height: 150px; transform-origin: 50% 100%; box-sizing: border-box; padding: 0 40px; display: flex; align-items: center; justify-content: center; gap: 26px; }

/* médaillons : plus clairs au survol */
.hero:hover .face, .slot:hover .face { filter: brightness(1.15); }
.key { position: absolute; left: 0; top: 14px; min-width: 22px; padding: 1px 0; background: #08090a; box-shadow: 0 0 0 2px #8f959a; font-size: 14px; font-weight: 700; color: #b9b2a2; text-align: center; }

.ew-screen button.hero { position: relative; flex: none; width: 124px; height: 150px; display: flex; flex-direction: column; align-items: center; justify-content: center; gap: 12px; }
.hero .key { top: 6px; }
.life { width: 124px; }

.slots { display: flex; gap: 12px; }
.ew-screen button.slot { position: relative; width: 96px; height: 150px; display: flex; flex-direction: column; align-items: center; justify-content: center; gap: 9px; }
.spawn { width: 70px; }
.count { min-width: 64px; padding: 1px 6px; box-sizing: border-box; background: #08090a; box-shadow: 0 0 0 2px #8f959a, 0 0 0 4px #07080a; font-size: 17px; font-weight: 700; color: #fff; font-variant-numeric: tabular-nums; }

.orders { flex: none; padding: 10px 14px; display: grid; grid-template-columns: auto 124px 124px; align-items: center; column-gap: 12px; row-gap: 10px; }
.who { font-family: Cinzel, 'Libre Caslon Text', Georgia, serif; font-weight: 800; font-size: 14px; letter-spacing: 2px; text-transform: uppercase; color: #b9b2a2; }

.spells { display: flex; gap: 14px; }
.spell { position: relative; flex: none; width: 70px; height: 70px; box-sizing: border-box; background: #08090a; box-shadow: 0 0 0 3px #07080a, 0 0 0 6px #8f959a, 0 0 0 9px #07080a; }
.spell.empty { opacity: 0.35; }
.ew-screen button.spell { background: #08090a; }
.ew-screen button.spell:hover { background: #08090a; filter: brightness(1.15); }
.spell.on { box-shadow: 0 0 0 3px #07080a, 0 0 0 7px #ffd23f, 0 0 0 10px #07080a, 0 0 16px 8px rgba(255, 210, 63, 0.55); }
.spell.off { opacity: 0.45; }
.cost { position: absolute; right: -6px; bottom: -8px; min-width: 30px; padding: 0 4px; background: #08090a; box-shadow: 0 0 0 2px #8f959a; font-size: 15px; font-weight: 700; color: #7fc4ff; text-align: center; }

.end { flex: none; width: 220px; display: flex; flex-direction: column; align-items: stretch; gap: 14px; }
.mana { display: grid; grid-template-columns: auto 1fr auto; align-items: center; gap: 10px; }
.mana-k { font-family: Cinzel, 'Libre Caslon Text', Georgia, serif; font-weight: 800; font-size: 14px; letter-spacing: 2px; text-transform: uppercase; color: #b9b2a2; }
.mana-v { min-width: 34px; font-size: 19px; font-weight: 700; color: #7fc4ff; text-align: right; font-variant-numeric: tabular-nums; }
</style>
