<script setup lang="ts">
// Formation (worldmap_formation_mc, WorldMapFormation.as) : à gauche le grand portrait 9:16 de
// l'unité choisie, sur toute la hauteur ; à droite la rangée du héros et des 6 unités équipées,
// puis la fiche de l'unité et la réserve, en 3 pages de 12 emplacements comme dans l'original
// (12, 8 et 12 unités, flèches qui bouclent), et les boutons.
// Portrait : image en hauteur quand l'unité en a une (tallPortraitOf) ; sinon son portrait carré,
// posé sur son fond flouté. Sans unité choisie, celui du héros, assombri.
// Règles d'origine : on choisit une unité équipée (Remove) ou une unité débloquée de la
// réserve (Equip) ; les unités verrouillées ou déjà équipées ne se choisissent pas dans la
// réserve ; Accessory et Skill s'ouvrent pour l'unité choisie.
import { computed, ref } from 'vue';
import type { MenuContext } from '../store';
import AccessoryScreen from './AccessoryScreen.vue';
import GearFrame from '../common/GearFrame.vue';
import MenuIcon from '../common/MenuIcon.vue';
import MenuPanel from '../common/MenuPanel.vue';
import MenuScreen, { type DecorGear } from '../common/MenuScreen.vue';
import SkillsScreen from './SkillsScreen.vue';
import StatBoard from '../common/StatBoard.vue';
import { ROSTER, ROSTER_PAGES, UI, portraitOf, surplusExp, tallPortraitOf, unitSheet, ITEM_BG, itemImage } from '../common/menuData';
import { showToast } from '../common/menuState';

const props = defineProps<{ ctx: MenuContext }>();
const { data, save } = props.ctx;

const DECOR: DecorGear[] = [
  { turn: 'cw', left: -150, bottom: -150, size: 380, light: 0.7 },
  { turn: 'ccw', right: -90, top: 250, size: 230, light: 0.8 },
  { turn: 'cw', left: 470, top: -60, size: 170, light: 0.8 },
  { turn: 'ccw', right: 240, bottom: -120, size: 240, light: 0.5 },
];

// selectEquipNum (99 : héros, 1..6), selectEquipID, selectSlotNum (1..30), selectSlotID
const equipNum = ref(0), equipId = ref(0), slotNum = ref(0), slotId = ref(0);
/** la sauvegarde n'est pas observée par Vue : compteur incrémenté à chaque changement (updateView) */
const rev = ref(0);
const sub = ref<'skills' | 'accessory' | null>(null);

const equipIdOf = (n: number) => (n === 99 ? save.data.heroId : save.data.equip[n - 1] ?? 0);
const name = (id: number) => data.units.find((u) => u.id === id)?.name_str ?? '';
const marks = (id: number) => ({ item: id > 0 && save.unit(id).item > 0, learn: surplusExp(data, save, id) });

const hero = computed(() => { void rev.value; return { id: save.data.heroId, ...marks(save.data.heroId) }; });
const slots = computed(() => {
  void rev.value;
  return [1, 2, 3, 4, 5, 6].map((n) => {
    const id = equipIdOf(n);
    return { n, id, name: name(id), ...marks(id), selected: equipNum.value === n };
  });
});
const units = computed(() => {
  void rev.value;
  return ROSTER.map((id, k) => {
    // stat : 0 verrouillée, 1 débloquée, 2 équipée
    const stat = save.unit(id).stat;
    return { k: k + 1, id, name: name(id), locked: stat <= 0, equipped: stat === 2, ...marks(id), selected: slotNum.value === k + 1 };
  });
});
/** unité choisie (rangée du haut ou réserve), 0 si aucune */
const selected = computed(() => (equipNum.value > 0 ? equipId.value : slotNum.value > 0 ? slotId.value : 0));
const sheet = computed(() => { void rev.value; return unitSheet(data, save, selected.value); });
/** accessoire porté par l'unité choisie (null : aucun, ou aucune unité choisie) */
const worn = computed(() => {
  void rev.value;
  const id = selected.value ? save.unit(selected.value).item : 0;
  const it = id > 0 ? data.items.find((x) => x.id === id) : undefined;
  return it ? { id: it.id, name: it.name_str, desc: it.desc } : null;
});

/** page de la réserve affichée (1..3) et ses 12 emplacements (null : emplacement vide) */
const page = ref(1);
const cells = computed(() => {
  const ids = ROSTER_PAGES[page.value - 1];
  return Array.from({ length: 12 }, (_, i) => units.value.find((u) => u.id === ids[i]) ?? null);
});
function turn(by: number) { page.value = ((page.value - 1 + by + ROSTER_PAGES.length) % ROSTER_PAGES.length) + 1; }

/** grand portrait : l'unité choisie, ou le héros (assombri) tant que rien n'est choisi */
const art = computed(() => {
  void rev.value;
  const id = selected.value || save.data.heroId;
  return { id, tall: tallPortraitOf(id), square: portraitOf(id), kind: selected.value ? data.units.find((u) => u.id === id)?.desc ?? '' : '' };
});

function selectEquip(n: number) {
  equipNum.value = equipId.value = 0;
  const id = equipIdOf(n);
  if (id > 0) { equipNum.value = n; equipId.value = id; slotNum.value = slotId.value = 0; }
}
function selectSlot(k: number) {
  slotNum.value = 0;
  const id = ROSTER[k - 1];
  if (id > 0 && save.unit(id).stat === 1) { slotNum.value = k; slotId.value = id; equipNum.value = equipId.value = 0; }
}

// Boutons : comme l'original, Remove pour une unité équipée, Equip pour une unité de la réserve
const removing = computed(() => equipNum.value >= 1 && equipNum.value <= 6);
function equip() {
  if (slotNum.value > 0) {
    const free = save.data.equip.indexOf(0);
    if (free >= 0) {
      save.data.equip[free] = slotId.value;
      save.unit(slotId.value).stat = 2;
      slotNum.value = slotId.value = 0;
    } else showToast('no equip slot available !');
  }
  rev.value++;
}
function remove() {
  if (equipId.value > 0 && removing.value) {
    save.data.equip[equipNum.value - 1] = 0;
    save.unit(equipId.value).stat = 1;
    equipNum.value = equipId.value = 0;
  } else showToast('empty slot !');
  rev.value++;
}
function closeSub() { sub.value = null; rev.value++; }
</script>

<template>
  <!-- masquée (pas démontée : la sélection reste) pendant Skills ou Accessory -->
  <MenuScreen v-show="!sub" title="Formation" :decor="DECOR" :bar-width="1340">
    <div class="showcase">
      <img class="top-gear" :src="`${UI}/frames/gear.svg`" alt="" draggable="false" />
      <MenuPanel class="frame">
        <Transition name="swap">
          <img v-if="art.tall" :key="art.id" class="art" :class="{ idle: !selected }" :src="art.tall" alt="" draggable="false" />
          <span v-else-if="art.square" :key="-art.id" class="art" :class="{ idle: !selected }">
            <img class="blur" :src="art.square.bg" alt="" draggable="false" />
            <span class="square">
              <img :src="art.square.bg" alt="" draggable="false" />
              <img :src="art.square.fg" alt="" draggable="false" />
            </span>
          </span>
        </Transition>
        <span class="shade" />
        <span v-if="sheet.name" class="plate">
          <span class="plate-name ew-ink">{{ sheet.name }}</span>
          <span v-if="art.kind" class="plate-kind">{{ art.kind }}</span>
        </span>
      </MenuPanel>
    </div>

    <div class="side">
      <div class="row">
        <button type="button" class="hero" aria-label="Select hero" @click="selectEquip(99)">
          <GearFrame ring="crown" class="fill" :unit="hero.id" :look="equipNum === 99 ? 'selected' : 'normal'">
            <template #over>
              <span v-if="hero.item" class="mark item" />
              <span v-if="hero.learn" class="mark learn" />
            </template>
          </GearFrame>
        </button>
        <button v-for="s in slots" :key="s.n" type="button" class="slot" :disabled="!s.id"
          :aria-label="s.id ? `Slot ${s.n}, ${s.name}` : `Slot ${s.n}, empty`" @click="selectEquip(s.n)">
          <GearFrame ring="crown" class="fill" :unit="s.id" :look="s.selected ? 'selected' : 'normal'">
            <template #over>
              <span v-if="s.item" class="mark item" />
              <span v-if="s.learn" class="mark learn" />
            </template>
          </GearFrame>
        </button>
      </div>

      <div class="lower">
        <MenuPanel class="roster">
          <button type="button" class="turn" aria-label="Previous page" @click="turn(-1)">
            <GearFrame ring="plate" class="fill"><svg class="arrow" viewBox="0 0 24 24" aria-hidden="true"><path d="M16 3 6 12l10 9z" /></svg></GearFrame>
          </button>
          <div class="well"><div class="grid">
            <template v-for="(u, i) in cells" :key="i">
              <button v-if="u" type="button" class="unit" :disabled="u.locked || u.equipped"
                :aria-label="u.locked ? 'Locked unit' : u.equipped ? `${u.name}, in the formation` : u.name" @click="selectSlot(u.k)">
                <GearFrame ring="studs" class="fill" :unit="u.locked ? 0 : u.id" :fade="u.equipped ? 0.5 : 1"
                  :look="u.locked ? 'off' : u.selected ? 'selected' : 'normal'">
                  <MenuIcon v-if="u.locked" :size="34" />
                  <template #over>
                    <span v-if="!u.locked && u.item" class="mark item" :style="{ opacity: u.equipped ? 0.5 : 1 }" />
                    <span v-if="u.learn" class="mark learn" />
                  </template>
                </GearFrame>
              </button>
              <span v-else class="unit" />
            </template>
          </div></div>
          <button type="button" class="turn" aria-label="Next page" @click="turn(1)">
            <GearFrame ring="plate" class="fill"><svg class="arrow" viewBox="0 0 24 24" aria-hidden="true"><path d="M8 3l10 9-10 9z" /></svg></GearFrame>
          </button>
          <div class="page">Page {{ page }} / {{ ROSTER_PAGES.length }}</div>
        </MenuPanel>
      </div>
    </div>

    <!-- fiche de l'unité choisie, à droite : même taille que le portrait, la réserve au centre -->
    <div class="showcase">
      <MenuPanel class="frame sheet">
        <StatBoard class="sheet-board" large :stats="sheet.stats" />
        <!-- accessoire porté par l'unité choisie -->
        <div v-if="worn" class="worn ew-board">
          <span class="worn-pic"><img :src="ITEM_BG" alt="" draggable="false" /><img :src="itemImage(worn.id)" alt="" draggable="false" /></span>
          <span class="worn-text">
            <span class="worn-k">Accessory</span>
            <span class="worn-name">{{ worn.name }}</span>
            <span class="worn-desc">{{ worn.desc }}</span>
          </span>
        </div>
      </MenuPanel>
    </div>

    <template #bar>
      <button v-if="removing" type="button" class="ew-btn ew-b1 wide" @click="remove">Remove</button>
      <button v-else type="button" class="ew-btn ew-b1 wide" :disabled="slotNum === 0" @click="equip">Equip</button>
      <button type="button" class="ew-btn ew-b2 wide" :disabled="!selected" @click="sub = 'accessory'">Accessory</button>
      <button type="button" class="ew-btn ew-b3 wide" :disabled="!selected" @click="sub = 'skills'">Skill</button>
      <button type="button" class="ew-btn ew-b4 wide" @click="ctx.closed()">Close</button>
    </template>
  </MenuScreen>

  <SkillsScreen v-if="sub === 'skills'" :ctx="ctx" :unit-id="selected" @close="closeSub" />
  <AccessoryScreen v-if="sub === 'accessory'" :ctx="ctx" :unit-id="selected" @close="closeSub" />
</template>

<style scoped>
.fill { width: 100%; height: 100%; }
/* Tailles en px de la scène 1920 × 824 ; en 16:9 la zone centrale gagne en hauteur : le portrait
   (qui garde ses proportions) s'élargit et les emplacements grandissent. */
.showcase { position: relative; flex: none; aspect-ratio: 0.59; margin-top: 18px; }
.top-gear { position: absolute; left: 50%; top: -46px; width: 108px; height: 108px; margin-left: -54px; user-select: none; }
.frame { position: absolute; inset: 0; }
.art { position: absolute; inset: 0; width: 100%; height: 100%; object-fit: cover; overflow: hidden; user-select: none; transition: filter 0.28s ease; }
.art.idle { filter: brightness(0.4) saturate(0.6); }
/* portrait carré : au milieu, fondu en haut et en bas dans son fond flouté */
.blur { position: absolute; inset: -12%; width: 124%; height: 124%; object-fit: cover; filter: blur(22px) brightness(0.55); }
.square {
  position: absolute; left: 0; right: 0; top: 50%; aspect-ratio: 1; transform: translateY(-58%);
  mask-image: linear-gradient(transparent, #000 14%, #000 86%, transparent);
}
.square > img { position: absolute; inset: 0; width: 100%; height: 100%; object-fit: cover; user-select: none; }
.shade { position: absolute; inset: 0; box-shadow: inset 0 0 0 3px #07080a, inset 0 0 26px rgba(0, 0, 0, 0.75); pointer-events: none; }
.plate {
  position: absolute; left: 0; right: 0; bottom: 0; padding: 46px 14px 14px; display: flex; flex-direction: column; align-items: center; gap: 2px;
  background: linear-gradient(transparent, rgba(7, 8, 10, 0.82) 46%, rgba(7, 8, 10, 0.94)); text-align: center; pointer-events: none;
}
.plate-name { font-family: Cinzel, 'Libre Caslon Text', Georgia, serif; font-weight: 800; font-size: 27px; letter-spacing: 1px; line-height: 1.15; color: #fff; }
.plate-kind { font-size: 15px; font-weight: 700; letter-spacing: 2.5px; text-transform: uppercase; color: #b9b2a2; }
.swap-enter-active, .swap-leave-active { transition: opacity 0.28s ease; }
.swap-enter-from, .swap-leave-to { opacity: 0; }

.side { flex-grow: 1; min-width: 0; display: flex; flex-direction: column; gap: 8px; }
.row { position: relative; flex: none; height: 156px; display: flex; align-items: center; justify-content: center; }
.hero { position: relative; flex: none; width: 156px; height: 156px; }
.slot { position: relative; flex: none; width: 130px; height: 130px; margin-left: -9px; }

.lower { flex-grow: 1; min-height: 0; display: flex; gap: 14px; }
.sheet { padding: 28px 12px 12px; display: flex; flex-direction: column; justify-content: flex-start; gap: 26px; }
.worn { margin: 0 9px; padding: 14px 16px; display: flex; align-items: center; gap: 16px; }
.worn-pic { position: relative; flex: none; width: 76px; height: 76px; }
.worn-pic img { position: absolute; inset: 0; width: 100%; height: 100%; user-select: none; }
.worn-text { min-width: 0; display: flex; flex-direction: column; gap: 2px; }
.worn-k { font-size: 14px; font-weight: 700; letter-spacing: 2.5px; text-transform: uppercase; color: #b9b2a2; }
.worn-name { font-size: 22px; font-weight: 700; color: #fff; }
.worn-desc { font-size: 15px; line-height: 1.3; color: #e6dcc4; }

/* réserve : flèche, 12 emplacements, flèche ; numéro de page dessous. Les emplacements prennent la
   place disponible : 6 × 2 quand la zone est large (21:9), 4 × 3 quand elle est haute (16:9). */
.roster {
  flex-grow: 1; min-width: 0; padding: 6px 10px 8px;
  display: grid; grid-template-columns: 84px minmax(0, 1fr) 84px; grid-template-rows: minmax(0, 1fr) auto; align-items: center; column-gap: 6px;
}
.well { align-self: stretch; min-width: 0; container-type: size; }
.grid {
  width: 100%; height: 100%; --cols: 6; --cell: clamp(96px, min(16.6cqw, 50cqh) - 10px, 190px);
  display: grid; grid-template-columns: repeat(var(--cols), minmax(0, 1fr)); align-content: center; row-gap: 8px;
}
@container (max-aspect-ratio: 16 / 10) {
  .grid { --cols: 4; --cell: clamp(96px, min(25cqw, 33.3cqh) - 10px, 190px); }
}
.unit { position: relative; justify-self: center; width: var(--cell); height: var(--cell); }
.turn { position: relative; width: 84px; height: 84px; }
.arrow { width: 46%; height: 46%; fill: #e6dcc4; stroke: #1a0c03; stroke-width: 2; stroke-linejoin: round; }
.turn:hover .arrow { fill: #ffe08a; }
.page { grid-column: 1 / -1; text-align: center; font-size: 19px; font-weight: 700; color: #e6dcc4; }

/* petits losanges : objet porté (bleu, en haut à gauche), compétence à apprendre (vert, en haut à droite) */
.mark {
  position: absolute; top: 7%; width: 18px; height: 18px; box-sizing: border-box; transform: rotate(45deg);
  border: 3px solid #140a04; pointer-events: none;
}
.item { left: 7%; background: linear-gradient(135deg, #ffffff, #7fb6e8 45%, #1f4f86); }
.learn { right: 7%; background: linear-gradient(135deg, #ffffff, #8fe07f 45%, #1f7a33); }

.wide { width: 280px; }

@media (prefers-reduced-motion: reduce) {
  .art, .swap-enter-active, .swap-leave-active { transition: none; }
}
</style>
