<script setup lang="ts">
// Choix du héros (cover_hero_select_mc, CoverHeroSelect.as), en « héros en vedette » : à gauche
// un train de trois engrenages (un par héros), au centre le grand portrait du héros affiché,
// à droite sa fiche (faction, nom, description du jeu, sort et construction, progression),
// puis Back, Erase et Start.
// Portraits : illustrations d'origine retravaillées avec Adobe Firefly (art/portraits/heros/,
// tallPortraitOf), affichées en entier dans le cadre et recadrées sur le visage dans les
// engrenages.
// Règles d'origine : chaque héros a son emplacement de sauvegarde ; cliquer un héros le choisit,
// charge son emplacement et joue son thème ; Start n'est actif qu'avec un héros choisi, Erase
// seulement s'il a une sauvegarde (après confirmation) ; une nouvelle partie reçoit ses deux
// unités de départ et commence par le prologue.
// À l'arrivée aucun héros n'est choisi, comme dans l'original : le premier est seulement affiché.
import { computed, ref } from 'vue';
import type { HeroActions } from '../store';
import GearFrame from '../common/GearFrame.vue';
import MenuPanel from '../common/MenuPanel.vue';
import MenuScreen, { type DecorGear } from '../common/MenuScreen.vue';
import { UI, skillImage, tallPortraitOf } from '../common/menuData';

const props = defineProps<{ actions: HeroActions }>();
const { save } = props.actions;

const DECOR: DecorGear[] = [
  { turn: 'cw', left: -270, top: 70, size: 460, light: 0.55 },
  { turn: 'ccw', left: 150, bottom: -80, size: 220, light: 0.5 },
  { turn: 'ccw', right: 90, top: -120, size: 300, light: 0.7 },
  { turn: 'cw', right: -70, bottom: 40, size: 210, light: 0.55 },
  { turn: 'cw', right: 300, bottom: -100, size: 160, light: 0.5 },
];

interface Power { /** compétence de game.json (abilities) : son image */ id: number; kind: string; name: string; text: string }
interface Hero {
  id: number;
  /** couleur du héros : filet sous le nom */
  ground: string;
  /** cadrage du grand portrait (object-position) */
  focus: string;
  /** recadrage sur le visage dans l'engrenage : largeur de l'image et décalages, en % du médaillon */
  face: { w: number; x: number; y: number };
  faction: string; name: string; desc: string;
  powers: Power[];
}
/**
 * Les trois héros (heroes_1..3) : nom et description de l'écran d'origine, faction de la fiche
 * d'unité (units.desc), sort et construction cités par la description (abilities).
 */
const HEROES: Hero[] = [
  { id: 1, ground: '#3f74b8', focus: '50% 30%', face: { w: 124, x: -13, y: -13 },
    faction: 'Haven', name: 'Viegraf the Red',
    desc: 'Swift-moving commander on the battlefield with a defensive, dynamic playstyle. His Shield spell and Wall summoning will assist your units in hit-and-run assaults and retreats.',
    powers: [
      { id: 58, kind: 'Spell', name: 'Shield', text: 'Temporary increase defense' },
      { id: 76, kind: 'Summoning', name: 'Wall', text: 'Build Wall' },
    ] },
  { id: 2, ground: '#8a4fc0', focus: '50% 0%', face: { w: 152, x: -24, y: -11 },
    faction: 'Necropolis', name: 'Queen Etheriea',
    desc: 'A queen that watches from behind and attacks with a devastating aerial lunge. Her Regen spell and Altar summoning will relieve your units with reliable healing.',
    powers: [
      { id: 59, kind: 'Spell', name: 'Regen', text: 'Temporary increase regeneration' },
      { id: 75, kind: 'Summoning', name: 'Altar', text: 'Build Altar (Healing)' },
    ] },
  { id: 3, ground: '#c2441c', focus: '50% 0%', face: { w: 139, x: -21, y: -24 },
    faction: 'Underworld', name: 'Skull Knight',
    desc: 'The lone wolf Skull Knight inspires terror in both his allies and enemies. His Rage spell and Fortress summoning will support your units for offensive assaults and sieges.',
    powers: [
      { id: 57, kind: 'Spell', name: 'Rage', text: 'Temporary increase attack power' },
      { id: 77, kind: 'Summoning', name: 'Fortress', text: 'Build Castle Defense (Attack+Healing)' },
    ] },
];
const portrait = (h: Hero) => tallPortraitOf(h.id) ?? '';

/** héros choisi (1..3) */
const hero = ref(0);
/** héros affiché en grand (le héros choisi ; le premier à l'arrivée) */
const shown = ref(1);
/** le héros choisi a une sauvegarde (Erase actif ; sinon Start commence une nouvelle partie) */
const hasSave = ref(false);
const rev = ref(0);
const confirming = ref(false);
const cards = computed(() => {
  void rev.value;
  return HEROES.map((h) => ({ ...h, progress: save.progressOf(h.id), selected: hero.value === h.id }));
});
const current = computed(() => cards.value.find((h) => h.id === shown.value) ?? cards.value[0]);

function select(id: number) {
  shown.value = id;
  if (hero.value === id) return;
  hero.value = id;
  hasSave.value = save.load(id);
  props.actions.theme(id);
}
// le premier héros est choisi dès l'arrivée (l'original n'en choisit aucun)
select(1);
function erase() {
  confirming.value = false;
  // le héros reste choisi, sans sauvegarde : Start commence une nouvelle partie
  if (hero.value) save.erase(hero.value);
  hasSave.value = false;
  rev.value++;
}
function start() {
  if (hero.value) props.actions.start(hero.value, !hasSave.value);
}
</script>

<template>
  <MenuScreen title="Hero" :title-width="520" :decor="DECOR" :bar-width="1340">
    <div class="layout">
      <!-- train d'engrenages : un héros par roue ; celle du héros choisi est dorée (seule marque du choix) -->
      <div class="train" role="group" aria-label="Heroes">
        <button v-for="h in cards" :key="h.id" type="button" class="wheel" :aria-label="h.name" :aria-pressed="h.selected" @click="select(h.id)">
          <GearFrame class="wheel-gear" :look="h.selected ? 'selected' : 'normal'" :fade="h.selected || h.id === shown ? 1 : 0.7">
            <img class="face" :src="portrait(h)" alt="" draggable="false"
              :style="{ width: `${h.face.w}%`, left: `${h.face.x}%`, top: `${h.face.y}%` }" />
          </GearFrame>
          <span class="ew-tag wheel-tag" :class="{ fresh: h.progress === null }">{{ h.progress === null ? 'New' : `${h.progress} %` }}</span>
        </button>
      </div>

      <!-- grand portrait : le cliquer choisit le héros affiché -->
      <button type="button" class="showcase" :aria-label="`Choose ${current.name}`" :aria-pressed="current.selected" @click="select(current.id)">
        <img class="top-gear" :src="`${UI}/frames/gear.svg`" alt="" draggable="false" />
        <MenuPanel class="frame">
          <Transition name="swap">
            <img :key="current.id" class="art" :src="portrait(current)" alt="" draggable="false" :style="{ objectPosition: current.focus }" />
          </Transition>
          <span class="shade" />
        </MenuPanel>
      </button>

      <!-- fiche du héros affiché -->
      <MenuPanel class="sheet">
        <div class="head">
          <div class="faction">{{ current.faction }} hero</div>
          <h2 class="name ew-ink">{{ current.name }}</h2>
          <span class="rule" :style="{ background: `linear-gradient(90deg, ${current.ground}, #8f959a 45%, transparent)` }" />
          <p class="desc">{{ current.desc }}</p>
        </div>
        <div class="powers">
          <div v-for="p in current.powers" :key="p.id" class="power">
            <GearFrame class="power-gear">
              <template v-if="skillImage(p.id)">
                <img class="pic" :src="skillImage(p.id)!.bg" alt="" draggable="false" />
                <img class="pic" :src="skillImage(p.id)!.fg" alt="" draggable="false" />
              </template>
            </GearFrame>
            <div class="power-text">
              <span class="power-kind">{{ p.kind }}</span>
              <span class="power-name">{{ p.name }}</span>
              <span class="power-desc">{{ p.text }}</span>
            </div>
          </div>
        </div>
        <div class="status ew-board">
          <template v-if="current.progress === null">
            <span class="status-label">New game</span>
            <span class="status-note">No saved data</span>
          </template>
          <template v-else>
            <span class="status-label">Progress</span>
            <span class="gauge" role="progressbar" aria-valuemin="0" aria-valuemax="100" :aria-valuenow="current.progress">
              <span class="gauge-fill" :style="{ width: `${current.progress}%` }" />
            </span>
            <span class="status-value">{{ current.progress }} %</span>
          </template>
        </div>
      </MenuPanel>
    </div>

    <template #bar>
      <div class="buttons">
        <button type="button" class="ew-btn ew-b1 wide" @click="actions.back()">Back</button>
        <button type="button" class="ew-btn ew-b2 wide" :disabled="!hero || !hasSave" @click="confirming = true">Erase</button>
        <button type="button" class="ew-btn ew-b3 wide" :disabled="!hero" @click="start">Start</button>
      </div>
    </template>
  </MenuScreen>

  <!-- confirmDialogYesNo de l'original (« Delete data ? »), dans le style des panneaux -->
  <div v-if="confirming" class="ew-screen veil" role="dialog" aria-label="Confirmation">
    <MenuPanel class="dialog">
      <div class="dialog-title ew-ink">Confirmation</div>
      <div class="dialog-text">Delete data ?</div>
      <div class="dialog-buttons">
        <button type="button" class="ew-btn ew-b1 choice" @click="erase">Yes</button>
        <button type="button" class="ew-btn ew-b4 choice" @click="confirming = false">No</button>
      </div>
    </MenuPanel>
  </div>
</template>

<style scoped>
/* Tailles en px de la scène 1920 × 824 ; en 16:9 la zone centrale gagne en hauteur : le portrait
   (qui garde ses proportions) et la fiche grandissent avec elle. */
.layout {
  flex-grow: 1; min-width: 0; display: flex; align-items: stretch; justify-content: center; gap: 44px; padding: 40px 0 16px;
  container-type: size;
}

/* roues : 190 px en 21:9, plus grandes quand la zone centrale gagne en hauteur */
.train { --d: clamp(190px, 33cqh, 250px); flex: none; width: calc(var(--d) * 1.38); display: flex; flex-direction: column; justify-content: center; }
/* Trois roues de 14 dents (pas de 360 / 14 = 25,71°) qui s'engrènent comme de vrais engrenages :
   entraxe de 0,94 d (0,38 d en largeur, 0,86 d en hauteur), pour que les dents entrent dans les
   creux de la voisine sans la toucher, et calage de chaque roue (--a) pour qu'une dent tombe
   en face d'un creux. Au survol le train tourne d'un pas, chaque roue en sens inverse de sa
   voisine. Seule la couronne dentée tourne : le visage reste droit. */
.wheel { position: relative; flex: none; width: var(--d); height: var(--d); margin-bottom: calc(var(--d) * -0.14); --a: 14.73deg; --turn: 25.714deg; }
.wheel:nth-child(2) { margin-left: calc(var(--d) * 0.38); --a: 1.87deg; --turn: -25.714deg; }
.wheel:nth-child(3) { margin-bottom: 0; --a: 7.13deg; }
.wheel-gear { width: 100%; height: 100%; }
.wheel-gear :deep(.ring) { transform: rotate(var(--a)); transition: transform 0.6s ease-in-out; }
.train:has(.wheel:hover) .wheel-gear :deep(.ring) { transform: rotate(calc(var(--a) + var(--turn))); }
.face { position: absolute; max-width: none; height: auto; user-select: none; }
/* étiquette du côté opposé à la roue voisine, pour laisser voir les dents qui s'engrènent */
.wheel-tag { left: 33%; bottom: 8%; width: 78px; font-size: 16px; z-index: 1; }
.wheel:nth-child(2) .wheel-tag { left: 67%; }
.wheel-tag.fresh { color: #ffe08a; }

.showcase { position: relative; flex: none; aspect-ratio: 0.63; text-align: left; }
.top-gear { position: absolute; left: 50%; top: -46px; width: 108px; height: 108px; margin-left: -54px; user-select: none; }
.frame { position: absolute; inset: 0; overflow: visible; }
.art { position: absolute; inset: 0; width: 100%; height: 100%; object-fit: cover; user-select: none; }
/* ombre intérieure du cadre, par-dessus l'illustration */
.shade { position: absolute; inset: 0; box-shadow: inset 0 0 0 3px #07080a, inset 0 0 26px rgba(0, 0, 0, 0.75); pointer-events: none; }
.swap-enter-active, .swap-leave-active { transition: opacity 0.28s ease; }
.swap-enter-from, .swap-leave-to { opacity: 0; }

/* fiche : textes plus grands quand la zone centrale gagne en hauteur */
.sheet { flex: none; width: 760px; display: flex; flex-direction: column; justify-content: space-between; gap: 14px; padding: 22px 30px 26px; }
.head { display: flex; flex-direction: column; }
.faction { font-family: Cinzel, 'Libre Caslon Text', Georgia, serif; font-weight: 800; font-size: 17px; letter-spacing: 4px; text-transform: uppercase; color: #b9b2a2; }
.name {
  margin: 2px 0 0; font-family: Cinzel, 'Libre Caslon Text', Georgia, serif; font-weight: 800; font-size: clamp(50px, 7.4cqh, 58px);
  letter-spacing: 1.5px; line-height: 1.15; color: #fff;
}
.rule { display: block; height: 4px; margin-top: 10px; box-shadow: 0 2px 0 #07080a; }
.desc { margin: clamp(18px, 4.5cqh, 40px) 0 0; font-size: clamp(21px, 3.3cqh, 26px); line-height: 1.5; font-weight: 700; color: #e6dcc4; }
.powers { display: flex; gap: 22px; }
.power { flex: 1 1 0; min-width: 0; display: flex; align-items: center; gap: 12px; }
.power-gear { width: clamp(104px, 17cqh, 136px); height: clamp(104px, 17cqh, 136px); }
.pic { position: absolute; inset: 0; width: 100%; height: 100%; user-select: none; }
.power-text { min-width: 0; display: flex; flex-direction: column; }
.power-kind { font-size: 14px; font-weight: 700; letter-spacing: 2.5px; text-transform: uppercase; color: #b9b2a2; }
.power-name { font-size: clamp(25px, 3.8cqh, 30px); font-weight: 700; line-height: 1.2; color: #fff; }
.power-desc { font-size: clamp(16px, 2.5cqh, 19px); line-height: 1.3; color: #e6dcc4; }
.status { margin: 0 9px 3px; height: 54px; padding: 0 20px; display: flex; align-items: center; gap: 18px; }
.status-label { flex: none; font-size: 22px; font-weight: 700; color: #fff; }
.status-note { font-size: 18px; color: #b9b2a2; }
.status-value { flex: none; min-width: 74px; text-align: right; font-size: 22px; font-weight: 700; color: #ffe08a; }
.gauge { flex-grow: 1; height: 16px; background: #1c1f22; box-shadow: 0 0 0 2px #8f959a, 0 0 0 4px #07080a; overflow: hidden; }
.gauge-fill { display: block; height: 100%; background: linear-gradient(#ffe08a, #d99a1c 55%, #9c6410); }

.buttons { flex-grow: 1; display: flex; align-items: center; justify-content: space-between; padding: 0 30px; }
.wide { width: 280px; }

.veil {
  position: fixed; inset: 0; z-index: 6; display: grid; place-items: center; background: rgba(0, 0, 0, 0.55);
  font-family: 'Libre Caslon Text', 'Book Antiqua', Palatino, Georgia, serif; color: #e6dcc4;
}
.dialog { width: min(560px, 90vw); padding: 22px 30px 26px; display: flex; flex-direction: column; align-items: center; gap: 16px; }
.dialog-title { font-size: 28px; font-weight: 700; }
.dialog-text { font-size: 22px; font-weight: 700; color: #fff; }
.dialog-buttons { display: flex; gap: 26px; margin-top: 6px; }
.choice { width: 190px; }

@media (prefers-reduced-motion: reduce) {
  .wheel-gear :deep(.ring), .swap-enter-active, .swap-leave-active { transition: none; }
}
</style>
