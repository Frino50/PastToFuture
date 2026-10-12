<script setup lang="ts">
// Carte du monde (WorldMap.as) et écrans des zones (WorldMapArea1..4.as).
// Carte du monde : la carte peinte en plein écran, un drapeau par zone débloquée (clic : la
// zone) et le drapeau vert du niveau bonus de la version HD. Zone : la même carte agrandie sur
// le quart de la zone, ses niveaux animés (« CLEAR ! » sous ceux déjà gagnés) et, en zone 4,
// le portail. Drapeaux et niveaux gardent leur taille d'origine à l'échelle de la scène et
// restent ancrés sur la carte (mapLayout.ts). La barre du bas est WorldMapBar.vue.
import { computed, onBeforeUnmount, onMounted, ref } from 'vue';
import type { MapView } from '../store';
import { UI } from '../common/menuData';
import WorldMapBar from './WorldMapBar.vue';
import {
  AREA_FLAGS, BONUS_FLAG, FLAG, NODE_ART, NODE_FRAMES, NODE_FRAME_S, NODES, PORTAL,
  areaLayout, nodeKind, stageScale, worldLayout,
} from './mapLayout';

const props = defineProps<{ view: MapView }>();

const size = ref({ w: window.innerWidth, h: window.innerHeight });
function resize() { size.value = { w: window.innerWidth, h: window.innerHeight }; }
let observer: ResizeObserver | undefined;

// animation des niveaux : 1, 2, 3, 2 (9 images Flash chacune), tous ensemble
const frame = ref(0);
let raf = 0;
const t0 = performance.now();
function tick(now: number) {
  const f = NODE_FRAMES[Math.floor((now - t0) / 1000 / NODE_FRAME_S) % NODE_FRAMES.length];
  if (f !== frame.value) frame.value = f;
  raf = requestAnimationFrame(tick);
}

onMounted(() => {
  window.addEventListener('resize', resize);
  observer = new ResizeObserver(resize);
  observer.observe(document.documentElement);
  raf = requestAnimationFrame(tick);
});
onBeforeUnmount(() => {
  window.removeEventListener('resize', resize);
  observer?.disconnect();
  cancelAnimationFrame(raf);
});

const img = (name: string) => `${UI}/map/${name}.avif`;
const px = (v: number) => `${v.toFixed(2)}px`;
const scale = computed(() => stageScale(size.value.w, size.value.h));

/** Carte affichée (position et taille en px) ; toScreen : point de l'écran d'origine d'une zone → px. */
const layout = computed<{ x: number; y: number; w: number; h: number; toScreen?: (x: number, y: number) => [number, number] }>(() => {
  const { w, h } = size.value;
  return props.view.area ? areaLayout(props.view.area, w, h) : worldLayout(w, h);
});
const bgStyle = computed(() => ({ left: px(layout.value.x), top: px(layout.value.y), width: px(layout.value.w), height: px(layout.value.h) }));

/** Drapeau planté au point at de la carte peinte (fractions 0 à 1). */
function flagStyle(at: [number, number]) {
  const l = layout.value, s = scale.value;
  return { left: px(l.x + at[0] * l.w - FLAG.footX * s), top: px(l.y + at[1] * l.h - FLAG.h * s), height: px(FLAG.h * s) };
}
const flags = computed(() => [1, 2, 3, 4].filter((a) => props.view.areas[a - 1]).map((a) => ({ area: a, style: flagStyle(AREA_FLAGS[a]) })));
const hovered = ref('');

/** Point de l'écran d'origine de la zone (unités de la scène) → px de la fenêtre. */
function at(x: number, y: number): [number, number] {
  return layout.value.toScreen?.(x, y) ?? [x, y];
}
const nodes = computed(() => {
  const a = props.view.area, s = scale.value;
  return props.view.nodes.flatMap((n) => {
    const pos = NODES[a]?.[n.button];
    if (!pos || !n.visible) return [];
    const [x, y] = at(pos[0], pos[1]);
    const art = NODE_ART[nodeKind(n.button)];
    return [{ node: n, art, style: { left: px(x), top: px(y), transform: `scale(${s.toFixed(4)})` } }];
  });
});
const portal = computed(() => {
  if (props.view.area !== PORTAL.area) return null;
  const s = scale.value;
  const [x, y] = at(PORTAL.x + PORTAL.w / 2, PORTAL.y + PORTAL.h / 2);
  return { left: px(x - (PORTAL.w / 2) * s), top: px(y - (PORTAL.h / 2) * s), width: px(PORTAL.w * s), height: px(PORTAL.h * s) };
});
/** Place de chaque lettre de « CLEAR ! » (la police du jeu se pose lettre par lettre). */
const CLEAR_X = [0, 13.8, 25.5, 37.35, 49.85, 63.15, 67.95];
const box = ([x, y, w, h]: [number, number, number, number]) => ({ left: `${x}px`, top: `${y}px`, width: `${w}px`, height: `${h}px` });
</script>

<template>
  <div class="world-map">
    <img class="map" :src="`${UI}/backgrounds/world-map.avif`" :style="bgStyle" alt="" draggable="false" />

    <template v-if="!view.area">
      <button
        v-for="f in flags" :key="f.area" type="button" class="flag" :style="f.style" :aria-label="`Area ${f.area}`"
        @pointerenter="hovered = `a${f.area}`" @pointerleave="hovered = ''" @click="view.openArea(f.area)"
      >
        <img :src="img(hovered === `a${f.area}` ? 'flag-hover' : 'flag')" alt="" draggable="false" />
      </button>
      <!-- niveau ajouté par la version HD : drapeau teinté en vert, qui ouvre directement le niveau -->
      <button
        type="button" class="flag bonus" :style="flagStyle(BONUS_FLAG)" :aria-label="view.bonus.title" :title="view.bonus.title"
        @pointerenter="hovered = 'bonus'" @pointerleave="hovered = ''" @click="view.bonus.open()"
      >
        <img :src="img(hovered === 'bonus' ? 'flag-hover' : 'flag')" alt="" draggable="false" />
      </button>
    </template>

    <template v-else>
      <img v-if="portal" class="portal" :src="img('portal')" :style="portal" alt="" draggable="false" />
      <button
        v-for="n in nodes" :key="n.node.button" type="button" class="node" :style="n.style" :aria-label="n.node.title"
        @pointerenter="n.node.hover()" @click="n.node.open()"
      >
        <img
          v-for="(name, i) in n.art.images" v-show="frame === i" :key="name"
          :src="img(name)" :style="box(n.art.boxes[i])" alt="" draggable="false"
        />
        <svg v-if="n.node.cleared" class="clear" width="1" height="1" overflow="visible">
          <text :x="CLEAR_X.map((x) => x + n.art.clear[0]).join(' ')" :y="n.art.clear[1]">CLEAR !</text>
        </svg>
      </button>
    </template>

    <WorldMapBar :actions="view.bar" />
  </div>
</template>

<style scoped>
.world-map { position: fixed; inset: 0; overflow: hidden; background: #000; }
.map, .portal { position: absolute; max-width: none; pointer-events: none; user-select: none; }
button { position: absolute; padding: 0; border: 0; border-radius: 0; background: none; cursor: pointer; }
button:hover { background: none; }
.flag img { display: block; height: 100%; width: auto; user-select: none; }
.bonus img { filter: hue-rotate(95deg) saturate(1.2); }
/* niveau : bouton sans taille au point du niveau, images en unités de la scène d'origine */
.node { width: 0; height: 0; transform-origin: 0 0; }
.node img { position: absolute; max-width: none; user-select: none; }
.clear { position: absolute; left: 0; top: 0; overflow: visible; pointer-events: none; }
.clear text { font: 20px 'EW Garamond', Garamond, serif; fill: #fff; white-space: pre; }
</style>
