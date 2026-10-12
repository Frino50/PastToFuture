<script setup lang="ts">
// Prologues et fins des héros (CutScene.as) : une page de texte à la fois, qui monte du bas
// dans une bande sur le fond de bois ; « Next » passe à la page suivante (à la dernière, ferme),
// la croix ferme. Textes, place de chaque page et hauteur de sa bande : data/cutscenes.json,
// repris des écrans d'origine (prologue_hero1..3_mc, ending_hero1..3_mc).
// Scène d'origine de 700 × 476 unités, à l'échelle de la fenêtre et centrée ; le bois couvre
// tout l'écran (ui/backgrounds/wood.avif).
import { computed, onBeforeUnmount, onMounted, ref } from 'vue';
import { UI } from '../common/menuData';
import { STAGE_H, STAGE_W, stageScale } from '../map/mapLayout';

/**
 * Une page : haut du texte (unités de la scène), bande où il apparaît [haut, hauteur], et ses
 * lignes : ligne de base (depuis le haut du texte), texte, et place de chaque lettre (la police
 * du jeu, extraite du SWF, n'a pas d'espacement utilisable : les lettres sont posées une à une).
 */
interface Page { y: number; band: [number, number]; lines: { y: number; text: string; x: number[] }[] }

const props = defineProps<{ name: string; close: () => void }>();

let pagesOnce: Promise<Record<string, Page[]>> | null = null;
const loadPages = () => (pagesOnce ??= fetch('/assets/data/cutscenes.json').then((r) => r.json()));

const pages = ref<Page[]>([]);
const index = ref(0);
const page = computed(() => pages.value[index.value]);
/** Le texte part de y = 345 et monte à sa place en 16 images Flash. */
const START_Y = 345;
const RISE_S = 16 / 22;

function next() {
  if (index.value >= pages.value.length - 1) props.close();
  else index.value++;
}
function key(e: KeyboardEvent) {
  if (e.key === 'Escape') props.close();
  else if (e.key === 'Enter' || e.key === ' ' || e.key === 'ArrowRight') { e.preventDefault(); next(); }
}

const size = ref({ w: window.innerWidth, h: window.innerHeight });
function resize() { size.value = { w: window.innerWidth, h: window.innerHeight }; }
let observer: ResizeObserver | undefined;
onMounted(async () => {
  window.addEventListener('resize', resize);
  window.addEventListener('keydown', key);
  observer = new ResizeObserver(resize);
  observer.observe(document.documentElement);
  pages.value = (await loadPages())[props.name] ?? [];
  if (!pages.value.length) props.close();
});
onBeforeUnmount(() => {
  window.removeEventListener('resize', resize);
  window.removeEventListener('keydown', key);
  observer?.disconnect();
});

const stage = computed(() => {
  const { w, h } = size.value, s = stageScale(w, h);
  return { transform: `translate(${(w - STAGE_W * s) / 2}px, ${(h - STAGE_H * s) / 2}px) scale(${s})` };
});
const hover = ref('');
const btn = (name: string) => `${UI}/buttons/${hover.value === name ? `${name}-hover` : name}.svg`;
</script>

<template>
  <div class="cutscene">
    <img class="wood" :src="`${UI}/backgrounds/wood.avif`" alt="" draggable="false" />
    <div class="stage" :style="stage">
      <div v-if="page" class="band" :style="{ top: `${page.band[0]}px`, height: `${page.band[1]}px` }">
        <div
          :key="index" class="text"
          :style="{ top: `${page.y - page.band[0]}px`, '--rise': `${START_Y - page.y}px`, animationDuration: `${RISE_S}s` }"
        >
          <svg width="700" :height="page.band[1] + 200" overflow="visible">
            <text v-for="(line, i) in page.lines" :key="i" :x="line.x.join(' ')" :y="line.y">{{ line.text }}</text>
          </svg>
        </div>
      </div>
      <button
        type="button" class="close" aria-label="Close" style="left: 648.05px; top: 15.35px; width: 36.55px; height: 34px"
        @pointerenter="hover = 'close'" @pointerleave="hover = ''" @click="close()"
      >
        <img :src="btn('close')" alt="" draggable="false" />
      </button>
      <button
        type="button" class="next" aria-label="Next" style="left: 623.85px; top: 423.65px; width: 60.75px; height: 28.75px"
        @pointerenter="hover = 'next'" @pointerleave="hover = ''" @click="next()"
      >
        <img :src="btn('next')" alt="" draggable="false" />
      </button>
    </div>
  </div>
</template>

<style scoped>
.cutscene { position: fixed; inset: 0; overflow: hidden; background: #000; }
.wood { position: absolute; inset: 0; width: 100%; height: 100%; object-fit: cover; pointer-events: none; user-select: none; }
.stage { position: absolute; left: 0; top: 0; width: 700px; height: 476px; transform-origin: 0 0; }
.band { position: absolute; left: 0; width: 700px; overflow: hidden; }
.text { position: absolute; left: 0; width: 700px; animation: rise linear both; }
.text svg { display: block; overflow: visible; }
.text text { font: 20px 'EW Caslon', 'Libre Caslon Text', serif; fill: #ffcc00; white-space: pre; }
@keyframes rise { from { transform: translateY(var(--rise)); } to { transform: none; } }
@media (prefers-reduced-motion: reduce) { .text { animation: none; } }
button { position: absolute; padding: 0; border: 0; border-radius: 0; background: none; cursor: pointer; }
button:hover { background: none; }
button img { display: block; width: 100%; height: 100%; user-select: none; }
</style>
