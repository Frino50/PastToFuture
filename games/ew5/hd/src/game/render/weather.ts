// Météo des niveaux (BackgroundMgr.weatherUpdate, SnowParticle.as, RainParticle.as) :
//   variante 1 : neige — un flocon toutes les 1 à 2 images, qui ondule en tombant ;
//   variante 2 : pluie — 200 gouttes toutes les 6 images, réparties sur la hauteur ;
//   variante 3 : pluie de sang (blood_drop_mc), comme la pluie.
// Dans l'original, les particules couvrent l'écran de 700 px ; ici la zone visible peut
// être plus large (écrans larges, zoom) : la quantité suit la largeur visible.
import type { InstancedRenderer } from 'flash-toolkit/runtime/renderer';
import { INST_STRIDE, I_A, I_B, I_C, I_D, I_TX, I_TY, type UnitAnimData, type UnitAtlas } from 'flash-toolkit/runtime/unitData';
import { FLASH_FPS } from '../gameData';
import { DT } from '../world';

const FF = FLASH_FPS * DT;
/** symbole de chaque variante (0 : pas de météo) */
export const WEATHER_SYMBOLS: Record<number, string> = { 1: 'snow_particle_mc', 2: 'rain_drop_mc', 3: 'blood_drop_mc' };
const SCREEN_W = 700;
/** haut de la vue de bataille dans le repère du jeu (battle.ts : 60 - VIEW_H) ; l'écran Flash s'arrêtait à -320 */
const TOP = -400;
const LIFE = 120;
const MAX = 4000;

export class Weather {
  private readonly data: UnitAnimData | null;
  private x = new Float32Array(MAX); private y = new Float32Array(MAX);
  private prevX = new Float32Array(MAX); private prevY = new Float32Array(MAX);
  private scale = new Float32Array(MAX); private vy = new Float32Array(MAX);
  private k = new Float32Array(MAX); private rad = new Float32Array(MAX);
  private life = new Float32Array(MAX);
  private count = 0;
  private delay = 0;

  constructor(atlas: UnitAtlas, private readonly variant: number) {
    const sym = WEATHER_SYMBOLS[variant];
    this.data = sym ? atlas.units.get(sym) ?? null : null;
  }

  /** Un pas de simulation ; [left, right] : zone visible (repère du jeu). */
  step(left: number, right: number) {
    if (!this.data) return;
    const snow = this.variant === 1;
    // particules existantes
    for (let i = 0; i < this.count; i++) {
      if (this.y[i] > 0) { this.removeAt(i--); continue; } // sous le sol
      this.prevX[i] = this.x[i]; this.prevY[i] = this.y[i];
      if (snow) {
        this.rad[i] += (this.k[i] / 180) * Math.PI * FF;
        this.x[i] -= Math.cos(this.rad[i]) * FF;
        this.y[i] += this.vy[i] * FF;
      } else {
        this.x[i] -= 5 * FF;
        this.y[i] += Math.random() * 50 * FF;
      }
      this.life[i] -= FF;
      if (this.life[i] <= 0) this.removeAt(i--);
    }
    // apparitions (compteur en images Flash)
    this.delay -= FF;
    if (this.delay > 0) return;
    const w = right - left;
    if (snow) {
      this.delay = 2 * Math.random();
      const n = Math.max(1, Math.round(w / SCREEN_W));
      for (let j = 0; j < n; j++) this.add(left + Math.random() * w, TOP - 10, true);
    } else {
      this.delay = 6;
      const n = Math.round((200 * w) / SCREEN_W);
      for (let j = 0; j < n; j++) this.add(left + Math.random() * w, TOP + Math.random() * 400, false);
    }
  }

  private add(x: number, y: number, snow: boolean) {
    if (this.count >= MAX) return;
    const i = this.count++;
    this.x[i] = this.prevX[i] = x;
    this.y[i] = this.prevY[i] = y;
    this.life[i] = LIFE;
    this.rad[i] = 0;
    if (snow) {
      this.scale[i] = 0.5 + Math.random();
      this.vy[i] = 1 + Math.random() * 2;
      this.k[i] = -Math.PI + Math.random() * Math.PI;
    } else {
      this.scale[i] = Math.round((Math.random() * 0.8 + 0.3) * 10) / 10;
    }
  }

  private removeAt(i: number) {
    const j = --this.count;
    if (i === j) return;
    this.x[i] = this.x[j]; this.y[i] = this.y[j]; this.prevX[i] = this.prevX[j]; this.prevY[i] = this.prevY[j];
    this.scale[i] = this.scale[j]; this.vy[i] = this.vy[j]; this.k[i] = this.k[j]; this.rad[i] = this.rad[j];
    this.life[i] = this.life[j];
  }

  draw(r: InstancedRenderer, alpha: number) {
    const data = this.data;
    if (!data || !this.count) return;
    const first = data.frameStart[0], pieces = data.frameCount[0];
    const inst = data.inst, packed = data.packed;
    let o = r.alloc(this.count * pieces) * 10;
    const f32 = r.f32, u32 = r.u32;
    for (let i = 0; i < this.count; i++) {
      const s = this.scale[i];
      const px = this.prevX[i] + (this.x[i] - this.prevX[i]) * alpha;
      const py = this.prevY[i] + (this.y[i] - this.prevY[i]) * alpha;
      for (let p = first * INST_STRIDE, q = first * 4, end = (first + pieces) * INST_STRIDE; p < end; p += INST_STRIDE, q += 4, o += 10) {
        f32[o] = inst[p + I_A] * s; f32[o + 1] = inst[p + I_B] * s; f32[o + 2] = inst[p + I_C] * s; f32[o + 3] = inst[p + I_D] * s;
        f32[o + 4] = inst[p + I_TX] * s + px; f32[o + 5] = inst[p + I_TY] * s + py;
        u32[o + 6] = packed[q]; u32[o + 7] = packed[q + 1]; u32[o + 8] = packed[q + 2]; u32[o + 9] = packed[q + 3];
      }
    }
  }
}
