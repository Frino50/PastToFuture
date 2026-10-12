<script setup lang="ts">
// Animation de fin de bataille (clear_mc « Victory!!! », defeat_mc « Defeat!!! ») : les lettres
// tombent une à une, une gerbe éclate, puis le mot repart. Jouée une fois à 22 images/s,
// par-dessus la bataille, sans bloquer les clics.
// Chaque animation est un dossier ui/battle/<victory|defeat>/ : animation.json et les images
// des éclats (effect-NN.svg). animation.json, repris de l'animation d'origine :
//   parts : morceaux (une image : fichier et boîte ; ou une lettre : texte, police, graisse,
//           taille, couleur, position de sa ligne de base ; Cinzel 800, police des bannières) ;
//   frames : pour chaque image, les morceaux affichés [morceau, a, b, c, d, tx, ty] (matrice),
//            ou null si l'image est la même que la précédente.
// Scène d'origine de 700 × 476 unités, à l'échelle de la fenêtre et centrée.
import { computed, onBeforeUnmount, onMounted, shallowRef } from 'vue';
import { UI } from '../common/menuData';

type Part =
  | { img: string; x: number; y: number; w: number; h: number }
  | { text: string; font: string; weight?: number; size: number; color: string; x: number; y: number };
interface Flipbook { fps: number; width: number; height: number; parts: Part[]; frames: (number[][] | null)[] }

const props = defineProps<{ kind: 'victory' | 'defeat' }>();

const cache = new Map<string, Promise<Flipbook>>();
const base = computed(() => `${UI}/battle/${props.kind}`);
const book = shallowRef<Flipbook | null>(null);
const shown = shallowRef<number[][]>([]);

let raf = 0;
onMounted(async () => {
  const url = `${base.value}/animation.json`;
  if (!cache.has(url)) cache.set(url, fetch(url).then((r) => r.json()));
  const b = await cache.get(url)!;
  book.value = b;
  // images des éclats et polices des lettres chargées avant de commencer
  await Promise.all(b.parts.map((p) => ('img' in p ? loadImage(`${base.value}/${p.img}`) : document.fonts.load(`${p.weight ?? 400} ${p.size}px '${p.font}'`).catch(() => {}))));
  const t0 = performance.now();
  let at = -1;
  const step = (now: number) => {
    const f = Math.min(b.frames.length - 1, Math.floor(((now - t0) / 1000) * b.fps));
    for (; at < f; at++) { const fr = b.frames[at + 1]; if (fr) shown.value = fr; }
    if (f < b.frames.length - 1) raf = requestAnimationFrame(step);
  };
  raf = requestAnimationFrame(step);
});
onBeforeUnmount(() => cancelAnimationFrame(raf));

function loadImage(src: string) {
  const img = new Image();
  img.src = src;
  return img.decode().catch(() => {});
}
const matrix = (m: number[]) => `matrix(${m.slice(1).join(' ')})`;
</script>

<template>
  <svg v-if="book" class="battle-end" :viewBox="`0 0 ${book.width} ${book.height}`" preserveAspectRatio="xMidYMid meet">
    <g v-for="(m, i) in shown" :key="i" :transform="matrix(m)">
      <template v-for="p in [book.parts[m[0]]]" :key="m[0]">
        <image v-if="'img' in p" :href="`${base}/${p.img}`" :x="p.x" :y="p.y" :width="p.w" :height="p.h" />
        <text v-else :x="p.x" :y="p.y" :fill="p.color" :style="{ fontFamily: `'${p.font}'`, fontWeight: p.weight ?? 400, fontSize: `${p.size}px` }">{{ p.text }}</text>
      </template>
    </g>
  </svg>
</template>

<style scoped>
.battle-end { position: fixed; inset: 0; width: 100%; height: 100%; pointer-events: none; overflow: visible; }
text { white-space: pre; }
</style>
