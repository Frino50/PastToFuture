<script setup lang="ts">
// Barre de bataille (battle_mc, BattleSystem.as) : le héros et sa vie, les six groupes d'unités
// (délai de renfort, nombre en vie), les ordres de marche, les sorts de la dernière unité
// choisie, le mana et le menu. Mêmes règles que l'original : un clic choisit ou retire un
// groupe, « All » commande tout le monde, « Selected » les groupes choisis.
// Dessinée pour 1920 × 150, collée en bas et mise à l'échelle de la fenêtre (BAR_H, store.ts).
import { onBeforeUnmount, onMounted, ref } from 'vue';
import { BAR_H, barScale, hud, type BattleHudActions } from '../store';
import { portraitOf, skillImage } from '../common/menuData';
import '../common/menu.css';

defineProps<{ actions: BattleHudActions }>();

const scale = ref(barScale());
function layout() { scale.value = barScale(); }
onMounted(() => window.addEventListener('resize', layout));
onBeforeUnmount(() => window.removeEventListener('resize', layout));
</script>

<template>
  <div class="ew-screen bar" :style="{ height: `${BAR_H * scale}px` }">
    <div class="row" :style="{ transform: `translateX(-50%) scale(${scale})` }">
      <!-- héros : touche 1 -->
      <button type="button" class="hero" :class="{ on: hud.heroSelected, danger: hud.danger }" :aria-pressed="hud.heroSelected" aria-label="Hero" @click="actions.toggle(-1)">
        <span class="face big"><template v-if="portraitOf(hud.heroId)"><img :src="portraitOf(hud.heroId)!.bg" alt="" draggable="false" /><img :src="portraitOf(hud.heroId)!.fg" alt="" draggable="false" /></template></span>
        <span class="key">1</span>
        <span class="life"><span class="fill" :class="{ low: hud.heroHp < 0.4 }" :style="{ width: `${Math.max(0, Math.min(1, hud.heroHp)) * 100}%` }" /></span>
      </button>

      <!-- groupes d'unités : touches 2 à 7 -->
      <div class="slots">
        <button v-for="(s, n) in hud.slots" :key="n" type="button" class="slot" :class="{ on: s.selected }" :aria-pressed="s.selected" :aria-label="s.name" :title="s.name" @click="actions.toggle(n)">
          <span class="spawn"><span class="fill" :style="{ width: `${s.spawn * 100}%` }" /></span>
          <span class="face"><template v-if="portraitOf(s.id)"><img :src="portraitOf(s.id)!.bg" alt="" draggable="false" /><img :src="portraitOf(s.id)!.fg" alt="" draggable="false" /></template></span>
          <span class="key">{{ n + 2 }}</span>
          <span class="count">{{ s.count }}/{{ s.pop }}</span>
        </button>
      </div>

      <!-- ordres de marche -->
      <div class="orders ew-board">
        <span class="who">All</span>
        <button type="button" class="ew-btn ew-b1 order" title="Z" @click="actions.allRetreat()">◀◀ Retreat</button>
        <button type="button" class="ew-btn ew-b1 order" title="X" @click="actions.allForward()">Advance ▶▶</button>
        <span class="who">Selected</span>
        <button type="button" class="ew-btn ew-b1 order" title="B" :disabled="!hud.anySelected" @click="actions.selRetreat()">◀ Retreat</button>
        <button type="button" class="ew-btn ew-b1 order" title="N" :disabled="!hud.anySelected" @click="actions.selForward()">Advance ▶</button>
      </div>

      <!-- sorts de la dernière unité choisie -->
      <div class="spells">
        <template v-for="n in 4" :key="n">
          <button v-if="hud.spells[n - 1]" type="button" class="spell" :class="{ on: hud.spells[n - 1].selected, off: hud.mana < hud.spells[n - 1].cost }"
            :aria-pressed="hud.spells[n - 1].selected" :aria-label="hud.spells[n - 1].name" :title="hud.spells[n - 1].name" @click="actions.spell(n - 1)">
            <template v-if="skillImage(hud.spells[n - 1].id)"><img :src="skillImage(hud.spells[n - 1].id)!.bg" alt="" draggable="false" /><img :src="skillImage(hud.spells[n - 1].id)!.fg" alt="" draggable="false" /></template>
            <span class="cost">{{ hud.spells[n - 1].cost }}</span>
          </button>
          <span v-else class="spell empty" />
        </template>
      </div>

      <!-- mana et menu -->
      <div class="end">
        <div class="mana">
          <span class="mana-k">Mana</span>
          <span class="gauge"><span class="fill" :style="{ width: `${Math.max(0, Math.min(1, hud.mana / hud.manaMax)) * 100}%` }" /></span>
          <span class="mana-v">{{ Math.floor(hud.mana) }}</span>
        </div>
        <button type="button" class="ew-btn ew-b3 menu" title="P" @click="actions.menu()">Menu</button>
      </div>
    </div>
  </div>
</template>

<style scoped>
.bar {
  position: fixed; left: 0; right: 0; bottom: 0; z-index: 2; box-sizing: border-box;
  background: url(/assets/ui/frames/steel-plate.svg) center / auto 100% #1c1f22;
  box-shadow: 0 -3px 0 #07080a, 0 -7px 0 #8f959a, 0 -10px 0 #07080a, 0 -16px 14px rgba(0, 0, 0, 0.55);
  font-family: 'Libre Caslon Text', 'Book Antiqua', Palatino, Georgia, serif; color: #e6dcc4; line-height: normal; user-select: none;
}
.row { position: absolute; left: 50%; bottom: 0; width: 1920px; height: 150px; transform-origin: 50% 100%; box-sizing: border-box; padding: 0 40px; display: flex; align-items: center; justify-content: center; gap: 26px; }
.fill { display: block; height: 100%; }

/* médaillons : portrait rond cerclé d'acier, d'or quand le groupe est choisi */
.face { position: relative; display: block; width: 78px; height: 78px; border-radius: 50%; overflow: hidden; background: #08090a; box-shadow: 0 0 0 3px #07080a, 0 0 0 7px #8f959a, 0 0 0 10px #07080a; }
.face.big { width: 104px; height: 104px; }
.face img, .spell img { position: absolute; inset: 0; width: 100%; height: 100%; }
.on .face { box-shadow: 0 0 0 3px #07080a, 0 0 0 8px #ffd23f, 0 0 0 11px #07080a, 0 0 16px 8px rgba(255, 210, 63, 0.55); }
.hero:hover .face, .slot:hover .face { filter: brightness(1.15); }
.key { position: absolute; left: 0; top: 14px; min-width: 22px; padding: 1px 0; background: #08090a; box-shadow: 0 0 0 2px #8f959a; font-size: 14px; font-weight: 700; color: #b9b2a2; text-align: center; }

.ew-screen button.hero { position: relative; flex: none; width: 124px; height: 150px; display: flex; flex-direction: column; align-items: center; justify-content: center; gap: 12px; }
.hero .key { top: 6px; }
.life { width: 124px; height: 12px; background: #08090a; box-shadow: 0 0 0 2px #07080a, 0 0 0 4px #8f959a; }
.life .fill { background: #5fd04a; transition: width 0.15s linear; }
.life .fill.low { background: #ff4a34; }
.danger .face { animation: danger 0.7s ease-in-out infinite alternate; }
@keyframes danger {
  from { box-shadow: 0 0 0 3px #07080a, 0 0 0 7px #8f959a, 0 0 0 10px #07080a; }
  to { box-shadow: 0 0 0 3px #07080a, 0 0 0 8px #ff4a34, 0 0 0 11px #07080a, 0 0 18px 10px rgba(255, 74, 52, 0.7); }
}

.slots { display: flex; gap: 12px; }
.ew-screen button.slot { position: relative; width: 96px; height: 150px; display: flex; flex-direction: column; align-items: center; justify-content: center; gap: 9px; }
.spawn { width: 70px; height: 7px; background: #08090a; box-shadow: 0 0 0 2px #07080a, 0 0 0 3px #8f959a; }
.spawn .fill { background: #ffe04a; }
.count { min-width: 64px; padding: 1px 6px; box-sizing: border-box; background: #08090a; box-shadow: 0 0 0 2px #8f959a, 0 0 0 4px #07080a; font-size: 17px; font-weight: 700; color: #fff; font-variant-numeric: tabular-nums; }

.orders { flex: none; padding: 10px 14px; display: grid; grid-template-columns: auto 124px 124px; align-items: center; column-gap: 12px; row-gap: 10px; }
.who { font-family: Cinzel, 'Libre Caslon Text', Georgia, serif; font-weight: 800; font-size: 14px; letter-spacing: 2px; text-transform: uppercase; color: #b9b2a2; }
.ew-screen button.order { height: 42px; font-size: 16px; }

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
.gauge { height: 14px; background: #08090a; box-shadow: 0 0 0 2px #07080a, 0 0 0 4px #8f959a; }
.gauge .fill { background: #4aa3ff; transition: width 0.15s linear; }
.mana-v { min-width: 34px; font-size: 19px; font-weight: 700; color: #7fc4ff; text-align: right; font-variant-numeric: tabular-nums; }
.ew-screen button.menu { height: 46px; font-size: 20px; }
@media (prefers-reduced-motion: reduce) { .danger .face { animation: none; box-shadow: 0 0 0 3px #07080a, 0 0 0 8px #ff4a34, 0 0 0 11px #07080a; } }
</style>
