// Transforme l'état de la simulation en instances pour le GPU.
// - Décor (fond en parallaxe + sol en mosaïque) dans le même tampon : même appel de dessin.
// - Ordre de profondeur (y) mis en cache : les unités ne changent jamais de y, on ne
//   retrie que lorsqu'une unité apparaît.
// - Interpolation : position entre deux pas de simulation, et matrices des pièces entre
//   deux images d'animation (22 images/s à l'origine → fluide à 60/120/144 Hz).
// - Écriture directe dans le tampon GPU ; couleurs et UV sont déjà encodés au chargement.
import type { InstancedRenderer } from 'flash-toolkit/runtime/renderer';
import { INST_STRIDE, I_A, I_B, I_C, I_D, I_NEXT, I_TX, I_TY, packRegion, type AtlasImage, type UnitAnimData, type UnitAtlas } from 'flash-toolkit/runtime/unitData';
import { DT, State, type World } from '../world';

export interface DrawOptions {
  /** Interpoler les matrices entre images d'animation (sinon : 22 images/s comme l'original). */
  smooth: boolean;
  /** Barres de vie au-dessus des unités (option « health bar » de l'original), si chargées. */
  bars?: HealthBarArt | null;
}

/** Morceaux de player_hbar_mc / enemy_hbar_mc : fond, barre (étirée selon les PV), cadre. */
export interface HealthBarArt { back: UnitAnimData; frame: UnitAnimData; ally: UnitAnimData; enemy: UnitAnimData }

/** Symboles des barres de vie (extraits par « npm run atlas »). */
export const HEALTH_BAR_SYMBOLS = ['hbar_back', 'hbar_frame', 'hbar_ally', 'hbar_enemy'];

export function healthBarArt(atlas: UnitAtlas): HealthBarArt | null {
  const [back, frame, ally, enemy] = HEALTH_BAR_SYMBOLS.map((n) => atlas.units.get(n));
  return back && frame && ally && enemy ? { back, frame, ally, enemy } : null;
}

const barM = [0, 0, 0, 0, 0, 0];

let sortKeys = new Float64Array(0);
let order = new Int32Array(0);
let orderCount = 0;
let orderVersion = -1;

function refreshOrder(world: World) {
  if (orderVersion === world.spawnVersion) return;
  orderVersion = world.spawnVersion;
  if (sortKeys.length < world.capacity) {
    sortKeys = new Float64Array(world.capacity);
    order = new Int32Array(world.capacity);
  }
  let n = 0;
  for (let i = 0; i < world.high; i++) {
    if (world.alive[i]) sortKeys[n++] = Math.round((world.y[i] + 100) * 16) * 1048576 + i;
  }
  const keys = sortKeys.subarray(0, n).sort();
  for (let k = 0; k < n; k++) order[k] = keys[k] % 1048576;
  orderCount = n;
}

export function drawUnits(r: InstancedRenderer, world: World, alpha: number, opt: DrawOptions) {
  refreshOrder(world);
  const fps = world.fps;
  const { alive, y, x, prevX, dir, state, anim, animTime, kind, kinds } = world;
  const smooth = opt.smooth;

  for (let o = 0; o < orderCount; o++) {
    const i = order[o];
    if (!alive[i]) continue; // mort et retiré depuis le dernier tri
    const k = kinds[kind[i]];
    const range = k.anims[anim[i]];
    const data = k.data;

    // Temps d'animation interpolé
    const t = animTime[i] + alpha * DT;
    let fade = 1;
    if (state[i] === State.Dead && !k.type.structure) {
      const dur = range.length / fps;
      if (t > dur) fade = Math.max(0, 1 - (t - dur));
    }
    let fpos = t * fps;
    if (range.loop) fpos %= range.length;
    else if (fpos > range.length - 1) fpos = range.length - 1;
    const fi = fpos | 0;
    const frac = smooth ? fpos - fi : 0;
    const frame = range.start + fi;

    // Transformation de l'unité : les dessins regardent à gauche (les bâtiments ne se retournent pas)
    const px = prevX[i] + (x[i] - prevX[i]) * alpha;
    const py = y[i] + world.prevLift[i] + (world.lift[i] - world.prevLift[i]) * alpha;
    // teinte d'état (brûlure, gel…) : remplace la couleur ajoutée, garde la page de l'atlas
    const tint = world.tint(i);
    const tintAdd = tint ? (tint[0] | (tint[1] << 8) | (tint[2] << 16)) >>> 0 : 0;
    const flip = k.type.structure ? 1 : -dir[i];
    const sc = world.scale[i];

    const count = data.frameCount[frame];
    const first = data.frameStart[frame];
    let w = r.alloc(count) * 10;
    const f32 = r.f32, u32 = r.u32, inst = data.inst, packed = data.packed;
    for (let p = first * INST_STRIDE, s = first * 4, end = (first + count) * INST_STRIDE; p < end; p += INST_STRIDE, s += 4, w += 10) {
      let a = inst[p + I_A], b = inst[p + I_B], c = inst[p + I_C], d = inst[p + I_D];
      let tx = inst[p + I_TX], ty = inst[p + I_TY];
      const nx = inst[p + I_NEXT];
      if (frac > 0 && nx >= 0) {
        const q = nx * INST_STRIDE;
        a += (inst[q + I_A] - a) * frac;
        b += (inst[q + I_B] - b) * frac;
        c += (inst[q + I_C] - c) * frac;
        d += (inst[q + I_D] - d) * frac;
        tx += (inst[q + I_TX] - tx) * frac;
        ty += (inst[q + I_TY] - ty) * frac;
      }
      f32[w] = flip * a * sc; f32[w + 1] = b * sc; f32[w + 2] = flip * c * sc; f32[w + 3] = d * sc;
      f32[w + 4] = flip * tx * sc + px; f32[w + 5] = ty * sc + py;
      u32[w + 6] = packed[s];
      u32[w + 7] = packed[s + 1];
      let mul = packed[s + 2];
      if (fade < 1) mul = ((mul & 0x00ffffff) | (Math.round((mul >>> 24) * fade) << 24)) >>> 0;
      u32[w + 8] = mul;
      u32[w + 9] = tint ? ((packed[s + 3] & 0xff000000) | tintAdd) >>> 0 : packed[s + 3];
    }

    // CharacterBase.updateHealthBar : enfant du clip, au-dessus du corps (au milieu pour les géants),
    // toujours rempli de gauche à droite, masqué en vol et à la mort
    const bars = opt.bars;
    if (bars && state[i] !== State.Dead && state[i] !== State.Fly) {
      const body = data.body;
      const h = body[3] - body[1];
      const by = h * sc > 300 ? -h * 0.5 : -(h + 10);
      barM[0] = sc; barM[3] = sc; barM[4] = px; barM[5] = py + by * sc;
      drawClip(r, bars.back, 0, barM);
      const ratio = Math.max(0, Math.min(1, world.hp[i] / world.maxHp[i]));
      if (ratio > 0) {
        barM[0] = sc * ratio; barM[4] = px - 15 * sc; barM[5] = py + (by - 3) * sc;
        drawClip(r, world.team[i] === 0 ? bars.ally : bars.enemy, 0, barM);
        barM[0] = sc; barM[4] = px; barM[5] = py + by * sc;
      }
      drawClip(r, bars.frame, 0, barM);
    }
  }
}

// --- Décor ------------------------------------------------------------------------------

/** Région encodée prête à copier, éventuellement réduite à une ligne (pour étirer un bord). */
function packed(im: AtlasImage, page: number, row?: 'top' | 'bottom'): Uint32Array {
  const uv = im.uv.slice(0, 4);
  // Un texel à l'intérieur sur chaque bord : sinon le filtrage (et les mipmaps) mélange
  // le bord de l'image avec le vide voisin de la page, ce qui trace une ligne claire aux
  // raccords des répétitions (ciel, sol et sa copie retournée).
  const texel = 1 / page;
  uv[0] += texel; uv[1] += texel; uv[2] -= texel; uv[3] -= texel;
  if (row === 'top') uv[3] = uv[1];
  if (row === 'bottom') uv[1] = uv[3];
  const out = new Uint32Array(4);
  packRegion(out, 0, uv, im.uv[4]);
  return out;
}

function pushQuad(r: InstancedRenderer, p: Uint32Array, x: number, y: number, w: number, h: number) {
  const o = r.alloc(1) * 10;
  const f32 = r.f32, u32 = r.u32;
  f32[o] = w; f32[o + 1] = 0; f32[o + 2] = 0; f32[o + 3] = h; f32[o + 4] = x; f32[o + 5] = y;
  u32[o + 6] = p[0]; u32[o + 7] = p[1]; u32[o + 8] = p[2]; u32[o + 9] = p[3];
}

/** Dessine l'image n d'un clip avec une matrice Flash [a, b, c, d, tx, ty]. */
function drawClip(r: InstancedRenderer, data: UnitAnimData, frame: number, m: number[]) {
  const count = data.frameCount[frame];
  const first = data.frameStart[frame];
  let w = r.alloc(count) * 10;
  const f32 = r.f32, u32 = r.u32, inst = data.inst, packed = data.packed;
  const [ma, mb, mc, md, mx, my] = m;
  for (let p = first * INST_STRIDE, q = first * 4, end = (first + count) * INST_STRIDE; p < end; p += INST_STRIDE, q += 4, w += 10) {
    const a = inst[p + I_A], b = inst[p + I_B], c = inst[p + I_C], d = inst[p + I_D], tx = inst[p + I_TX], ty = inst[p + I_TY];
    f32[w] = ma * a + mc * b; f32[w + 1] = mb * a + md * b;
    f32[w + 2] = ma * c + mc * d; f32[w + 3] = mb * c + md * d;
    f32[w + 4] = ma * tx + mc * ty + mx; f32[w + 5] = mb * tx + md * ty + my;
    u32[w + 6] = packed[q]; u32[w + 7] = packed[q + 1]; u32[w + 8] = packed[q + 2]; u32[w + 9] = packed[q + 3];
  }
}

/**
 * Décor du niveau (BackgroundMgr) : fond (back_*_mc), sol (bg_*_mc, bande de 1400 px répétée)
 * et animations d'ambiance (feuillages, neige, lave…), aux hauteurs d'origine.
 */
export class Background {
  private ground: AtlasImage;
  private sky: AtlasImage;
  private gTile: Uint32Array;
  private sTile: Uint32Array;
  private sTop: Uint32Array;
  /** y monde du haut de la bande de sol (bg_*_mc dans le Flash, sol de jeu à 0). */
  readonly groundTop: number;
  /** y monde du bas du fond. */
  readonly skyBottom: number;
  /** 0 = fixe à l'écran, 1 = suit le monde. */
  readonly parallax = 0.45;
  private decor: { data: UnitAnimData; m: number[] }[];
  private backDecor: { data: UnitAnimData; m: number[] }[];
  /** décor en calques (parallaxe par calque) : remplace le fond et le sol */
  private layers: { im: AtlasImage; tile: Uint32Array; edge: Uint32Array | null; y: number; parallax: number; fill?: 'top' | 'bottom' }[] | null;

  constructor(atlas: UnitAtlas) {
    const bg = atlas.background;
    if (!bg) throw new Error('Décor non chargé');
    this.ground = bg.ground;
    this.sky = bg.back;
    this.groundTop = bg.ground.y;
    this.skyBottom = bg.back.y + bg.back.height;
    this.gTile = packed(this.ground, atlas.page);
    this.sTile = packed(this.sky, atlas.page);
    this.sTop = packed(this.sky, atlas.page, 'top');
    const anim = (list: { symbol: string; m: number[] }[]) => list
      .map((d) => ({ data: atlas.units.get(d.symbol)!, m: d.m }))
      .filter((d) => d.data);
    this.layers = bg.layers?.map((l) => ({ im: l, tile: packed(l, atlas.page), edge: l.fill ? packed(l, atlas.page, l.fill) : null, y: l.y, parallax: l.parallax, fill: l.fill })) ?? null;
    this.decor = anim(bg.decor);
    this.backDecor = anim(bg.backDecor);
  }

  /** Dessine le décor visible entre viewX0 et viewX1 (monde), caméra en camX, au temps t (s). */
  draw(r: InstancedRenderer, viewX0: number, viewX1: number, viewY0: number, viewY1: number, camX: number, t = 0) {
    const huge = 1e4;
    const frameAt = (d: UnitAnimData) => Math.floor(t * 22) % d.frameCount.length;
    if (this.layers) {
      // chaque calque défile à sa vitesse et se répète en x ; son bord haut ou bas est prolongé
      for (const l of this.layers) {
        const w = l.im.width, h = l.im.height, shift = camX * (1 - l.parallax);
        for (let n = Math.floor((viewX0 - shift) / w); n * w + shift < viewX1; n++) {
          const x = n * w + shift;
          pushQuad(r, l.tile, x, l.y, w + 0.5, h);
          if (l.edge && l.fill === 'top' && viewY0 < l.y) pushQuad(r, l.edge, x, l.y - huge, w + 0.5, huge + 0.5);
          if (l.edge && l.fill === 'bottom' && viewY1 > l.y + h) pushQuad(r, l.edge, x, l.y + h - 0.5, w + 0.5, huge);
        }
      }
      return;
    }
    // Fond : défile moins vite que le monde (parallaxe), se répète en x
    const sw = this.sky.width, sh = this.sky.height;
    const shift = camX * (1 - this.parallax);
    const skyTop = this.skyBottom - sh;
    const s0 = Math.floor((viewX0 - shift) / sw);
    for (let n = s0; n * sw + shift < viewX1; n++) {
      const sx = n * sw + shift;
      pushQuad(r, this.sTile, sx, skyTop, sw + 0.5, sh);
      if (viewY0 < skyTop) pushQuad(r, this.sTop, sx, skyTop - huge, sw + 0.5, huge);
      for (const d of this.backDecor) drawClip(r, d.data, frameAt(d.data), [d.m[0], d.m[1], d.m[2], d.m[3], d.m[4] + sx, d.m[5]]);
    }
    // Sol : bande de 1400 px répétée, prolongée vers le bas par une copie retournée
    // (raccord parfait, l'herbe continue au lieu d'une bande étirée)
    const gw = this.ground.width, gh = this.ground.height;
    const g0 = Math.floor(viewX0 / gw);
    const bottom = this.groundTop + gh;
    for (let n = g0; n * gw < viewX1; n++) {
      pushQuad(r, this.gTile, n * gw, this.groundTop, gw + 0.5, gh);
      // la copie chevauche d'un pixel : pas de jour entre les deux
      if (viewY1 > bottom) pushQuad(r, this.gTile, n * gw, bottom - 1 + gh, gw + 0.5, -gh);
    }
    // Animations du sol, à leurs positions d'origine (le terrain d'origine fait 3 bandes)
    for (const d of this.decor) {
      if (d.m[4] < viewX0 - 600 || d.m[4] > viewX1 + 600) continue;
      drawClip(r, d.data, frameAt(d.data), d.m);
    }
  }
}
