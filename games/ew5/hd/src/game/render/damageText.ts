// Chiffres de dégâts et textes d'état (DamageText.as, CharacterBase.setHitDamageText) :
// « -42 », « +120 », « BURN », « FREEZE »… dans la police du jeu (xscale gras 16 px, contour
// noir), en 6 couleurs. Ils partent vers le haut, retombent et disparaissent après 20 images.
//
// Pour rester rapide avec des centaines de coups par seconde, ce ne sont pas des éléments
// DOM : les glyphes sont dessinés une fois au chargement dans une planche (canvas), rangée
// dans l'atlas, et chaque lettre est une instance du même appel de dessin que les unités.
import type { InstancedRenderer } from 'flash-toolkit/runtime/renderer';
import { packRegion, type AtlasImage } from 'flash-toolkit/runtime/unitData';
import { FLASH_FPS } from '../gameData';
import { DT } from '../world';

/** damage_mc, damage_burn_mc, damage_heal_mc, damage_poison_mc, damage_freeze_mc, damage_shock_mc */
export const enum TextStyle { Hit, Burn, Heal, Poison, Freeze, Shock }
const COLORS = ['#d70000', '#e59900', '#33cc00', '#9a66ff', '#66ccff', '#ffe76d'];
/** caractères utilisés : chiffres, signes, lettres de BURN POISON FREEZE STUN RAGE SHIELD REGEN */
const CHARS = '0123456789-+ABDEFGHILNOPRSTUZ';
const FONT_SIZE = 16;
/** rendu des glyphes à 2× : nets quand on zoome */
const RES = 2;
const PAD = 3;
const MAX_CHARS = 8;
const MAX_TEXTS = 1000;
/** images Flash par pas de simulation */
const FF = FLASH_FPS * DT;

interface Glyph { x: number; y: number; w: number; h: number; adv: number }

/** Planche des glyphes (6 styles × CHARS), à passer à loadUnitAtlas comme image en plus. */
export async function buildGlyphSheet(fontFamily: string) {
  const font = `bold ${FONT_SIZE * RES}px '${fontFamily}', sans-serif`;
  try { await document.fonts.load(font); } catch { /* police de secours */ }
  const probe = document.createElement('canvas').getContext('2d')!;
  probe.font = font;
  const cellH = Math.ceil(FONT_SIZE * 1.3 * RES) + PAD * 2 * RES;
  const widths = [...CHARS].map((c) => probe.measureText(c).width);
  const rowW = widths.reduce((t, w) => t + Math.ceil(w) + PAD * 2 * RES, 0);
  const canvas = document.createElement('canvas');
  canvas.width = rowW;
  canvas.height = cellH * COLORS.length;
  const ctx = canvas.getContext('2d')!;
  ctx.font = font;
  ctx.textBaseline = 'top';
  ctx.lineJoin = 'round';
  // GLOWFILTER noir (flou 2, force 10) : un contour épais
  ctx.lineWidth = 3 * RES;
  ctx.strokeStyle = '#000';
  const glyphs: Glyph[][] = [];
  COLORS.forEach((color, s) => {
    const row: Glyph[] = [];
    let x = 0;
    const y = s * cellH;
    [...CHARS].forEach((c, k) => {
      const w = Math.ceil(widths[k]) + PAD * 2 * RES;
      ctx.strokeText(c, x + PAD * RES, y + PAD * RES);
      ctx.fillStyle = color;
      ctx.fillText(c, x + PAD * RES, y + PAD * RES);
      row.push({ x, y, w, h: cellH, adv: widths[k] / RES });
      x += w;
    });
    glyphs.push(row);
  });
  const bitmap = await createImageBitmap(canvas, { premultiplyAlpha: 'premultiply' });
  return { bitmap, glyphs };
}

export class DamageTexts {
  /** une région encodée par (style, caractère) */
  private packed: Uint32Array;
  private size: Float32Array;
  private adv: Float32Array;
  private x = new Float32Array(MAX_TEXTS); private y = new Float32Array(MAX_TEXTS);
  private prevX = new Float32Array(MAX_TEXTS); private prevY = new Float32Array(MAX_TEXTS);
  private vx = new Float32Array(MAX_TEXTS); private vy = new Float32Array(MAX_TEXTS);
  private life = new Float32Array(MAX_TEXTS);
  private style = new Uint8Array(MAX_TEXTS);
  private len = new Uint8Array(MAX_TEXTS);
  private chars = new Uint8Array(MAX_TEXTS * MAX_CHARS);
  private width = new Float32Array(MAX_TEXTS);
  private count = 0;
  private index = new Map<string, number>([...CHARS].map((c, k) => [c, k]));

  constructor(glyphs: Glyph[][], image: AtlasImage) {
    const n = COLORS.length * CHARS.length;
    this.packed = new Uint32Array(n * 4);
    this.size = new Float32Array(n * 2);
    this.adv = new Float32Array(n);
    const [u0, v0, u1, v1, layer] = image.uv;
    const su = (u1 - u0) / image.width, sv = (v1 - v0) / image.height;
    glyphs.forEach((row, s) => row.forEach((g, k) => {
      const id = s * CHARS.length + k;
      packRegion(this.packed, id * 4, [u0 + g.x * su, v0 + g.y * sv, u0 + (g.x + g.w) * su, v0 + (g.y + g.h) * sv], layer);
      this.size[id * 2] = g.w / RES;
      this.size[id * 2 + 1] = g.h / RES;
      this.adv[id] = g.adv;
    }));
  }

  clear() { this.count = 0; }

  /** setHitDamageText(x, y, texte, style) : vitesse de départ -0,5..0,5 et 3..4 vers le haut. */
  spawn(text: string, style: TextStyle, x: number, y: number) {
    if (this.count >= MAX_TEXTS) return;
    const i = this.count++;
    this.x[i] = this.prevX[i] = x;
    this.y[i] = this.prevY[i] = y;
    this.vx[i] = -0.5 + Math.random();
    this.vy[i] = 3 + Math.random();
    this.life[i] = 20;
    this.style[i] = style;
    let n = 0, w = 0;
    for (const c of text.slice(0, MAX_CHARS)) {
      const k = this.index.get(c);
      if (k === undefined) continue;
      this.chars[i * MAX_CHARS + n++] = k;
      w += this.adv[style * CHARS.length + k];
    }
    this.len[i] = n;
    this.width[i] = w;
  }

  /** DamageText.frameHandle : x += vx ; y -= vy ; vy -= 0,5 ; 20 images de vie. */
  step() {
    for (let i = 0; i < this.count; i++) {
      this.prevX[i] = this.x[i]; this.prevY[i] = this.y[i];
      this.x[i] += this.vx[i] * FF;
      this.y[i] -= this.vy[i] * FF;
      this.vy[i] -= 0.5 * FF;
      this.life[i] -= FF;
      if (this.life[i] <= 0) this.removeAt(i--);
    }
  }

  private removeAt(i: number) {
    const j = --this.count;
    if (i === j) return;
    this.x[i] = this.x[j]; this.y[i] = this.y[j]; this.prevX[i] = this.prevX[j]; this.prevY[i] = this.prevY[j];
    this.vx[i] = this.vx[j]; this.vy[i] = this.vy[j]; this.life[i] = this.life[j];
    this.style[i] = this.style[j]; this.len[i] = this.len[j]; this.width[i] = this.width[j];
    this.chars.copyWithin(i * MAX_CHARS, j * MAX_CHARS, j * MAX_CHARS + MAX_CHARS);
  }

  /** Lettres en instances : texte centré, haut du champ à 12,6 px au-dessus du point d'origine. */
  draw(r: InstancedRenderer, alpha: number) {
    for (let i = 0; i < this.count; i++) {
      const n = this.len[i];
      if (!n) continue;
      const px = this.prevX[i] + (this.x[i] - this.prevX[i]) * alpha;
      const py = this.prevY[i] + (this.y[i] - this.prevY[i]) * alpha - 12.6 - PAD;
      let cx = px - this.width[i] / 2 - PAD;
      let o = r.alloc(n) * 10;
      const f32 = r.f32, u32 = r.u32, base = this.style[i] * CHARS.length;
      for (let c = 0; c < n; c++, o += 10) {
        const id = base + this.chars[i * MAX_CHARS + c];
        f32[o] = this.size[id * 2]; f32[o + 1] = 0; f32[o + 2] = 0; f32[o + 3] = this.size[id * 2 + 1];
        f32[o + 4] = cx; f32[o + 5] = py;
        u32[o + 6] = this.packed[id * 4]; u32[o + 7] = this.packed[id * 4 + 1];
        u32[o + 8] = this.packed[id * 4 + 2]; u32[o + 9] = this.packed[id * 4 + 3];
        cx += this.adv[id];
      }
    }
  }
}
