<script setup lang="ts">
// Écran titre (cover_mc, Cover.as) en 21:9 : l'illustration élargie remplit tout l'écran,
// avec un bouton Play peint à l'emplacement de celui d'origine sur la scène 700 × 476.
// « Continue » est hors de l'écran dans l'original et ne fait rien : il n'est pas repris.
// Ajout de la version HD : braises qui montent des flammes du démon, lueurs bleu-blanc qui
// tombent côté ange, œil du démon qui rougeoie (coverEmbers.ts), cheveux de l'ange qui
// ondulent et air qui tremble au-dessus des flammes du démon (coverWarp.ts). Au clic sur PLAY :
// zoom et fondu au noir, puis le choix du héros apparaît en fondu.
// Deux versions de l'illustration au choix (bouton en bas à droite, choix retenu par le navigateur) :
// l'originale élargie et une version repeinte avec plus de détails (art/fonds/accueil-21x9-peint.png).
import { computed, onBeforeUnmount, onMounted, ref } from 'vue';
import { startEmbers } from './coverEmbers';
import { startWarp } from './coverWarp';

const emit = defineEmits<{ play: [] }>();
const UI = '/assets/ui';

/** Position et taille en unités de la scène d'origine (--u px par unité). */
const box = (x: number, y: number, w: number, h: number) => ({
  left: `calc(${x} * var(--u))`, top: `calc(${y} * var(--u))`,
  width: `calc(${w} * var(--u))`, height: `calc(${h} * var(--u))`,
});

// Bouton Play : centré sur l'emplacement de btn_newgame (261.85 × 366.5, 174 × 64)

// Illustration : originale ou repeinte (même cadrage, les effets restent à leur place)
const ARTS = { original: 'title-screen', painted: 'title-screen-painted' } as const;
type Art = keyof typeof ARTS;
const ART_KEY = 'ew5-cover-art';
function savedArt(): Art {
  try { return localStorage.getItem(ART_KEY) === 'painted' ? 'painted' : 'original'; } catch { return 'original'; }
}
const art = ref<Art>(savedArt());
const artSrc = computed(() => `${UI}/backgrounds/${ARTS[art.value]}.avif`);
function switchArt() {
  art.value = art.value === 'original' ? 'painted' : 'original';
  try { localStorage.setItem(ART_KEY, art.value); } catch { /* navigation privée : choix non retenu */ }
  // l'air qui tremble et les cheveux qui ondulent sont pris dans l'image affichée
  stopWarp();
  if (warp.value) stopWarp = startWarp(warp.value, artSrc.value);
}
// l'autre version, chargée à l'avance : le changement est immédiat
onMounted(() => { new Image().src = `${UI}/backgrounds/${ARTS[art.value === 'original' ? 'painted' : 'original']}.avif`; });
const embers = ref<HTMLCanvasElement>();
const warp = ref<HTMLCanvasElement>();
let stopEmbers = () => {}, stopWarp = () => {};

// Sortie (ajout de la version HD) : zoom de l'illustration et fondu au noir, puis le choix du
// héros apparaît en fondu (rideau d'App.vue). Sans animation si le système le demande.
const LEAVE_MS = window.matchMedia('(prefers-reduced-motion: reduce)').matches ? 0 : 800;
const leaving = ref(false);
function play() {
  if (leaving.value) return;
  leaving.value = true;
  setTimeout(() => emit('play'), LEAVE_MS);
}

onMounted(() => {
  if (embers.value) stopEmbers = startEmbers(embers.value);
  if (warp.value) stopWarp = startWarp(warp.value, artSrc.value);
});
onBeforeUnmount(() => { stopEmbers(); stopWarp(); });
</script>

<template>
  <div class="cover" :class="{ leaving }">
    <!-- illustration et ses effets : zooment ensemble à la sortie -->
    <div class="scene">
      <img class="bg" :src="artSrc" alt="" draggable="false" />
      <canvas ref="warp" class="fx" aria-hidden="true" />
      <canvas ref="embers" class="fx" aria-hidden="true" />
    </div>
    <div class="stage">
      <button type="button" class="play" :style="box(235, 359.5, 230, 77)" aria-label="Play" @click="play">
        <img :src="`${UI}/buttons/play.avif`" alt="" draggable="false" />
        <img class="on" :src="`${UI}/buttons/play-hover.avif`" alt="" draggable="false" />
      </button>
    </div>
    <button type="button" class="art-switch" :aria-label="art === 'original' ? 'Show the painted artwork' : 'Show the original artwork'" @click="switchArt">
      {{ art === 'original' ? 'Painted artwork' : 'Original artwork' }}
    </button>
  </div>
</template>

<style scoped>
.cover {
  position: fixed; inset: 0; overflow: hidden; background: #000;
  /* une unité de la scène d'origine (700 × 476), ajustée à la fenêtre */
  --u: min(calc(100vh / 476), calc(100vw / 700));
}
.bg { position: absolute; inset: 0; width: 100%; height: 100%; object-fit: cover; object-position: center top; }
.fx { position: absolute; inset: 0; width: 100%; height: 100%; pointer-events: none; }
.stage {
  position: absolute; left: 50%; top: 50%; transform: translate(-50%, -50%);
  width: calc(700 * var(--u)); height: calc(476 * var(--u));
}
/* Bouton Play peint (art/accueil/) : repos et survol superposés, fondu de l'un à l'autre */
.play {
  position: absolute; padding: 0; border: 0; background: none; cursor: pointer;
  filter: drop-shadow(0 calc(4 * var(--u)) calc(6 * var(--u)) rgba(0, 0, 0, 0.6));
}
.play img { position: absolute; inset: 0; width: 100%; height: 100%; pointer-events: none; user-select: none; }
.play .on { opacity: 0; transition: opacity 0.25s; }
.play:hover .on, .play:focus-visible .on { opacity: 1; }
.play:focus-visible { outline: none; }
.play:active { transform: translateY(1px); }
/* Choix de l'illustration : discret, en bas à droite de l'écran */
.art-switch {
  position: absolute; right: 16px; bottom: 14px; padding: 6px 12px; cursor: pointer;
  font-family: 'Libre Caslon Text', Georgia, serif; font-size: 13px; letter-spacing: 0.06em;
  color: rgba(242, 226, 180, 0.75); text-shadow: 0 1px 2px #000;
  background: rgba(8, 6, 4, 0.45); border: 1px solid rgba(242, 207, 122, 0.3); border-radius: 2px;
  transition: color 0.2s, border-color 0.2s, background 0.2s, opacity 0.35s;
}
.art-switch:hover, .art-switch:focus-visible { color: #fff3cf; border-color: rgba(242, 207, 122, 0.8); background: rgba(8, 6, 4, 0.7); outline: none; }
.leaving .art-switch { opacity: 0; pointer-events: none; }

/* Sortie : l'illustration zoome vers le centre, le logo et PLAY s'effacent, l'écran passe au noir */
.scene {
  position: absolute; inset: 0;
  transform-origin: 50% 45%;
  transition: transform 0.8s cubic-bezier(0.55, 0, 0.75, 0.2);
}
.stage { transition: opacity 0.35s ease-in; }
.cover::after {
  content: ''; position: absolute; inset: 0; background: #000; pointer-events: none;
  opacity: 0; transition: opacity 0.8s ease-in;
}
.leaving .scene { transform: scale(1.18); }
.leaving .stage { opacity: 0; }
.leaving::after { opacity: 1; }
.leaving .play { cursor: default; }
@media (prefers-reduced-motion: reduce) {
  .scene, .stage, .cover::after, .play .on { transition: none; }
}
</style>
