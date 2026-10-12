<script setup lang="ts">
// Compétences (worldmap_formation_skill_mc, WorldMapFormationSkill.as) d'après la maquette
// art/maquettes/ecrans/Skills.dc.html : fiche de l'unité à gauche, ses 9 compétences en
// 3 chaînes de 3 à droite, avec leurs images d'origine en HD (cadenas si verrouillée).
// Règles d'origine : la 1re compétence de chaque chaîne est toujours accessible, les suivantes
// après la précédente ; une compétence coûte rank × 15 points d'expérience ; apprise, elle
// affiche MAX.
import { computed, ref } from 'vue';
import type { MenuContext } from '../store';
import GearFrame from '../common/GearFrame.vue';
import MenuIcon from '../common/MenuIcon.vue';
import MenuPanel from '../common/MenuPanel.vue';
import MenuScreen, { type DecorGear } from '../common/MenuScreen.vue';
import StatBoard from '../common/StatBoard.vue';
import { skillCost, skillImage, unitSheet } from '../common/menuData';
import { showToast } from '../common/menuState';

const props = defineProps<{ ctx: MenuContext; unitId: number }>();
const emit = defineEmits<{ close: [] }>();
const { data, save } = props.ctx;

const DECOR: DecorGear[] = [
  { turn: 'cw', left: -150, bottom: -160, size: 420, light: 0.6 },
  { turn: 'ccw', left: 232, bottom: -118, size: 210, light: 0.5 },
  { turn: 'cw', right: 250, top: -100, size: 250, light: 0.7 },
  { turn: 'ccw', right: -70, top: 330, size: 170, light: 0.55 },
  { turn: 'cw', left: 520, top: -60, size: 130, light: 0.5 },
];

const row = data.units.find((u) => u.id === props.unitId);
// CharTotalStat.unlockAbility : les 9 compétences possibles de l'unité
const abilities = (row?.abilities ?? []).map((n) => data.abilities.find((a) => a.name_id === n));
const rev = ref(0);
/** compétence choisie (1..9), 0 si aucune */
const slotNum = ref(0);

const unit = () => save.unit(props.unitId);
const cells = computed(() => {
  void rev.value;
  const learned = unit().abilities;
  return abilities.map((ab, k) => {
    const has = (learned[k] ?? 0) > 0;
    const open = has || k % 3 === 0 || (learned[k - 1] ?? 0) > 0;
    return {
      n: k + 1, ab, has, open, link: k % 3 !== 0,
      image: skillImage(ab?.id ?? 0),
      tag: !open ? '' : has ? 'MAX' : String(skillCost(ab)),
      selected: slotNum.value === k + 1,
    };
  });
});
const chains = computed(() => [cells.value.slice(0, 3), cells.value.slice(3, 6), cells.value.slice(6, 9)]);
const current = computed(() => cells.value[slotNum.value - 1]);
const info = computed(() => {
  const ab = current.value?.ab;
  if (!ab) return '';
  return `[${ab.name_str}] ${ab.desc}` + (ab.spell_manacost && /^s_/.test(ab.name_id) ? ` (cost:${ab.spell_manacost}mp)` : '');
});
const sheet = computed(() => { void rev.value; return unitSheet(data, save, props.unitId); });
const exp = computed(() => { void rev.value; return unit().exp; });

function learn() {
  const c = current.value;
  if (!c || c.has) return;
  const u = unit(), cost = skillCost(c.ab);
  if (u.exp >= cost) {
    u.abilities[c.n - 1] = c.ab?.id ?? 0;
    u.exp = Math.max(u.exp - cost, 0);
    slotNum.value = 0;
  } else showToast('not enough exp!');
  rev.value++;
}
</script>

<template>
  <MenuScreen title="Skills" :decor="DECOR" :bar-width="1340">
    <MenuPanel class="card">
      <div class="head">
        <GearFrame class="portrait" :unit="unitId" />
        <div class="exp">{{ exp }} exp</div>
      </div>
      <StatBoard class="board" large :name="sheet.name" :stats="sheet.stats" />
    </MenuPanel>

    <MenuPanel class="tree">
      <div v-for="(chain, r) in chains" :key="r" class="chain">
        <template v-for="c in chain" :key="c.n">
          <span v-if="c.link" class="link" :style="{ opacity: c.open ? 1 : 0.4 }" />
          <button type="button" class="skill" :disabled="!c.open" :aria-label="c.open ? c.ab?.name_str : 'Locked skill'"
            @click="slotNum = c.n">
            <GearFrame class="skill-gear" :fade="c.open && !c.has ? 0.5 : 1"
              :look="c.selected ? 'selected' : c.open ? 'normal' : 'off'"
              :ground="c.open ? '#0b0908' : 'radial-gradient(circle at 50% 30%, #1c1f22 0%, #1c1f22 34%, #0b0908 35%, #0b0908 100%)'">
              <template v-if="c.open && c.image">
                <img class="pic" :src="c.image.bg" alt="" draggable="false" />
                <img class="pic" :src="c.image.fg" alt="" draggable="false" />
              </template>
              <MenuIcon v-else-if="!c.open" :size="34" />
              <template #over>
                <span v-if="c.tag" class="ew-tag tag" :class="{ cost: !c.has }">{{ c.tag }}</span>
              </template>
            </GearFrame>
          </button>
        </template>
      </div>
    </MenuPanel>

    <template #bar>
      <div class="info ew-ink">{{ info }}</div>
      <div class="buttons">
        <button type="button" class="ew-btn ew-b1 wide" :disabled="!current || current.has" @click="learn">Learn</button>
        <button type="button" class="ew-btn ew-b4 wide" @click="emit('close')">Close</button>
      </div>
    </template>
  </MenuScreen>
</template>

<style scoped>
.card { flex: none; width: 430px; padding: 8px 14px 14px; display: flex; flex-direction: column; gap: 12px; }
.head { display: flex; align-items: center; gap: 4px; }
.portrait { width: 176px; height: 176px; }
.exp {
  flex-grow: 1; height: 58px; display: flex; align-items: center; justify-content: flex-end; padding-right: 36px;
  background: url(/assets/ui/frames/button-2.svg) center / 100% 100% no-repeat;
  font-size: 22px; font-weight: 700; color: #1c140a; filter: drop-shadow(0 3px 2px rgba(0, 0, 0, 0.7));
}
.board { flex-grow: 1; }

.tree { flex-grow: 1; min-width: 0; display: flex; flex-direction: column; justify-content: space-evenly; align-items: center; }
.chain { display: flex; align-items: flex-start; }
.link {
  flex: none; width: 150px; height: 16px; margin: 54px -10px 0;
  background: linear-gradient(180deg, #e3e6e8 0%, #e3e6e8 22%, #8f959a 22%, #8f959a 64%, #4b5055 64%, #4b5055 100%);
  box-shadow: 0 0 0 3px #07080a;
}
.skill { position: relative; flex: none; width: 190px; display: flex; flex-direction: column; align-items: center; }
.skill-gear { width: 124px; height: 124px; }
/* image d'origine de la compétence (disque de couleur puis icône), dans le médaillon */
.pic { position: absolute; inset: 0; width: 100%; height: 100%; user-select: none; }
.tag { bottom: -8px; width: 74px; font-size: 17px; }
.tag.cost { color: #e6dcc4; }

.info { font-size: 21px; font-weight: 700; color: #e6dcc4; min-width: 0; }
.buttons { flex: none; display: flex; gap: 40px; }
.wide { width: 280px; }
</style>
