<script setup lang="ts">
// Accessoires (worldmap_formation_acc_mc, WorldMapFormationAcc.as) d'après la maquette
// art/maquettes/ecrans/Accessory.dc.html : fiche de l'unité et objet porté à gauche, les
// 30 objets d'un coup à droite, avec leurs images d'origine en HD (rangés par famille, puis les spéciaux en 3 × 3).
// Règles d'origine : réserve d'un objet = valeur − 1 (0 : jamais trouvé, 1 : trouvé mais aucun
// en réserve) ; on ne choisit qu'un objet en réserve ; Equip rend l'objet porté à la réserve ;
// Remove demande de choisir d'abord l'objet porté ; les écarts de statistiques comparent
// l'objet choisi à l'objet porté.
import { computed, ref } from 'vue';
import { totalStats } from '../../game/gameData';
import type { MenuContext } from '../store';
import GearFrame from '../common/GearFrame.vue';
import MenuPanel from '../common/MenuPanel.vue';
import MenuScreen, { type DecorGear } from '../common/MenuScreen.vue';
import StatBoard from '../common/StatBoard.vue';
import { ITEM_BG, ITEM_FAMILIES, ITEM_SPECIALS, itemImage, unitSheet } from '../common/menuData';

const props = defineProps<{ ctx: MenuContext; unitId: number }>();
const emit = defineEmits<{ close: [] }>();
const { data, save } = props.ctx;

const DECOR: DecorGear[] = [
  { turn: 'ccw', right: -160, bottom: -150, size: 430, light: 0.6 },
  { turn: 'cw', right: 250, bottom: -110, size: 200, light: 0.5 },
  { turn: 'cw', left: 300, top: -110, size: 260, light: 0.7 },
  { turn: 'ccw', left: -80, top: 300, size: 180, light: 0.55 },
];

const row = data.units.find((u) => u.id === props.unitId);
const rev = ref(0);
// selectEquipNum (1 : l'objet porté), selectEquipID, selectSlotNum (1..30), selectSlotID
const equipNum = ref(0), equipId = ref(0), slotNum = ref(0), slotId = ref(0);

const unit = () => save.unit(props.unitId);
// itemGetValue : 0 jamais trouvé, 1 trouvé mais aucun en réserve, n = n − 1 en réserve
const count = (id: number) => save.data.items[id - 1] ?? 0;
const setCount = (id: number, v: number) => { save.data.items[id - 1] = Math.min(Math.max(v, 0), 99); };
const item = (id: number) => data.items.find((it) => it.id === id);
const abilityOfItem = (id: number) => data.abilities.find((a) => a.name_id === item(id)?.ability_name_id);

const cell = (id: number) => {
  const v = count(id);
  return {
    id, name: item(id)?.name_str ?? '',
    known: v >= 1, stock: v > 1, total: v >= 1 ? String(v - 1) : '',
    selected: v > 1 && slotNum.value === id,
  };
};
const families = computed(() => { void rev.value; return ITEM_FAMILIES.map((fam) => fam.map((col) => col.map(cell))); });
const specials = computed(() => { void rev.value; return ITEM_SPECIALS.map(cell); });
const worn = computed(() => { void rev.value; return unit().item; });

const sheet = computed(() => {
  void rev.value;
  const s = unitSheet(data, save, props.unitId);
  if (!row || (equipId.value === 0 && slotId.value === 0)) return s;
  // écarts : getTotalHP / getTotalATK (sans objet) × (bonus de l'objet choisi − bonus de l'objet porté)
  const base = totalStats(data, row, { abilities: unit().abilities, item: 0 });
  const a0 = abilityOfItem(worn.value), a1 = abilityOfItem(slotId.value);
  const signed = (v: number) => (v === 0 ? '' : v > 0 ? `+${v}` : String(v));
  s.stats[0].delta = signed(Math.trunc(base.health * (a1?.health_boost ?? 0) - base.health * (a0?.health_boost ?? 0)));
  s.stats[1].delta = signed(Math.trunc(base.attack * (a1?.damage_mult ?? 0) - base.attack * (a0?.damage_mult ?? 0)));
  s.stats[2].delta = signed((a1?.pop ?? 0) - (a0?.pop ?? 0));
  return s;
});
/** objet décrit dans la barre du bas : l'objet choisi dans la réserve, sinon l'objet porté */
const info = computed(() => {
  const none = equipId.value === 0 && slotId.value === 0;
  const it = (none ? undefined : item(slotId.value)) ?? item(worn.value);
  return it ? `${it.name_str}. ${it.desc}` : '';
});

function selectWorn() {
  equipId.value = equipNum.value = 0;
  if (worn.value > 0) { equipId.value = worn.value; equipNum.value = 1; slotNum.value = slotId.value = 0; }
}
function selectItem(id: number) {
  slotNum.value = 0;
  if (count(id) > 1) { slotNum.value = slotId.value = id; equipId.value = equipNum.value = 0; }
}
function equip() {
  if (slotNum.value > 0) {
    const u = unit();
    if (u.item > 0) setCount(u.item, count(u.item) + 1);
    setCount(slotId.value, count(slotId.value) - 1);
    u.item = slotId.value;
    slotNum.value = slotId.value = 0;
  }
  rev.value++;
}
function remove() {
  if (equipNum.value > 0) {
    if (equipId.value > 0) {
      unit().item = 0;
      setCount(equipId.value, count(equipId.value) + 1);
    }
    equipNum.value = equipId.value = 0;
  }
  rev.value++;
}
</script>

<template>
  <MenuScreen title="Accessory" :decor="DECOR" :bar-width="1500">
    <MenuPanel class="card">
      <div class="head">
        <GearFrame class="portrait" :unit="unitId" />
        <button type="button" class="worn" :disabled="!worn" :aria-label="worn ? `Equipped: ${item(worn)?.name_str}` : 'No accessory equipped'"
          @click="selectWorn">
          <GearFrame class="fill" :look="equipNum === 1 ? 'selected' : 'normal'">
            <template v-if="worn">
              <img class="pic" :src="ITEM_BG" alt="" draggable="false" />
              <img class="pic" :src="itemImage(worn)" alt="" draggable="false" />
            </template>
          </GearFrame>
        </button>
      </div>
      <StatBoard class="board" large :name="sheet.name" :stats="sheet.stats" />
    </MenuPanel>

    <MenuPanel class="stock">
      <div class="shelves">
        <div class="families">
          <div v-for="(fam, f) in families" :key="f" class="family">
           <div v-for="(col, c) in fam" :key="c" class="column">
            <button v-for="it in col" :key="it.id" type="button" class="item" :disabled="!it.stock"
              :aria-label="it.known ? it.name : 'Unknown accessory'" @click="selectItem(it.id)">
              <GearFrame class="item-gear" :fade="it.stock ? 1 : 0.3" :look="it.selected ? 'selected' : it.stock ? 'normal' : 'dim'">
                <template v-if="it.known">
                  <img class="pic" :src="ITEM_BG" alt="" draggable="false" />
                  <img class="pic" :src="itemImage(it.id)" alt="" draggable="false" />
                </template>
              </GearFrame>
              <span v-if="it.known" class="ew-tag total">{{ it.total }}</span>
            </button>
           </div>
          </div>
        </div>
        <div class="specials">
          <button v-for="it in specials" :key="it.id" type="button" class="item" :disabled="!it.stock"
            :aria-label="it.known ? it.name : 'Unknown accessory'" @click="selectItem(it.id)">
            <GearFrame class="item-gear" :fade="it.stock ? 1 : 0.3" :look="it.selected ? 'selected' : it.stock ? 'normal' : 'dim'">
              <template v-if="it.known">
                <img class="pic" :src="ITEM_BG" alt="" draggable="false" />
                <img class="pic" :src="itemImage(it.id)" alt="" draggable="false" />
              </template>
            </GearFrame>
            <span v-if="it.known" class="ew-tag total">{{ it.total }}</span>
          </button>
        </div>
      </div>
    </MenuPanel>

    <template #bar>
      <div class="info ew-ink">{{ info }}</div>
      <div class="buttons">
        <button type="button" class="ew-btn ew-b1 wide" :disabled="equipNum !== 0 || slotNum === 0" @click="equip">Equip</button>
        <button type="button" class="ew-btn ew-b2 wide" :disabled="equipNum === 0" @click="remove">Remove</button>
        <button type="button" class="ew-btn ew-b4 wide" @click="emit('close')">Close</button>
      </div>
    </template>
  </MenuScreen>
</template>

<style scoped>
.fill { width: 100%; height: 100%; }
/* image d'origine de l'objet (HD), sur son fond, dans le médaillon */
.pic { position: absolute; inset: 0; width: 100%; height: 100%; user-select: none; }
.card { flex: none; width: 430px; padding: 8px 14px 14px; display: flex; flex-direction: column; gap: 12px; }
.head { display: flex; align-items: center; justify-content: center; gap: 10px; }
.portrait { width: 176px; height: 176px; }
.worn { position: relative; flex: none; width: 128px; height: 128px; }
.board { flex-grow: 1; }

/* Familles alignées en haut, le tout centré dans le panneau. Les engrenages prennent la place
   disponible : 4 rangées en hauteur, 9 colonnes en largeur (124 px en 21:9). */
.stock { flex-grow: 1; min-width: 0; container-type: size; display: flex; align-items: center; justify-content: center; }
.shelves { display: flex; align-items: flex-start; gap: 90px; --g: clamp(92px, min(25cqh - 16px, (100cqw - 360px) / 9), 150px); }
.families { display: flex; gap: 40px; }
.family { display: flex; gap: 6px; }
.column { display: flex; flex-direction: column; }
.specials { display: grid; grid-template-columns: repeat(3, var(--g)); column-gap: 20px; }
.item { position: relative; flex: none; width: var(--g); height: calc(var(--g) + 14px); display: block; }
.item-gear { width: var(--g); height: var(--g); }
.total { bottom: 2px; width: 50px; padding: 1px 0; font-size: 16px; }

.info { font-size: 20px; font-weight: 700; color: #e6dcc4; min-width: 0; }
.buttons { flex: none; display: flex; gap: 26px; }
.wide { width: 240px; }
</style>
