// Brouillard de guerre (BackgroundMgr : fog_of_war_mc, fogUpdate, isInsideFog).
// - x_fog : position de l'unité alliée la plus avancée (jamais en recul) ;
// - le brouillard avance de 10 px par image jusqu'à rester à 700 px de x_fog ;
// - son bord commence à fog.x + 945 : dégradé transparent → noir sur 390 px, puis noir ;
// - aucun ordre ni sort au-delà de fog.x + 1100 ;
// - certains niveaux le lèvent entièrement (x_fog = 3600 : niveaux 10 et 12, épreuves 3 et 5).
// Le dégradé d'origine est reproduit dans une petite image générée au chargement.
import type { InstancedRenderer } from 'flash-toolkit/runtime/renderer';
import { packRegion, type AtlasImage } from 'flash-toolkit/runtime/unitData';
import { FLASH_FPS } from '../gameData';
import { DT } from '../world';

const FF = FLASH_FPS * DT;
const FOG_DISTANCE = 700;
/** bord gauche de la forme (fog_of_war_mc) */
const EDGE = 945;
/** largeur du dégradé : moitié opaque à 145 px, opaque à 390 px */
const GRADIENT = 390;
const NO_ORDER = 1100;
/** niveaux où BattleControlEnemy met x_fog = 3600 */
const REVEALED = new Set([10, 12, 53, 55]);
const COLS = 64;

/** Image du dégradé (COLS × 4 px, noir, alpha croissant), à ranger dans l'atlas. */
export async function buildFogImage() {
  const canvas = document.createElement('canvas');
  canvas.width = COLS;
  canvas.height = 4;
  const ctx = canvas.getContext('2d')!;
  for (let c = 0; c < COLS; c++) {
    const d = ((c + 0.5) / COLS) * GRADIENT;
    const a = d < 145 ? (0.5 * d) / 145 : Math.min(1, 0.5 + (0.5 * (d - 145)) / (GRADIENT - 145));
    ctx.fillStyle = `rgba(0,0,0,${a.toFixed(3)})`;
    ctx.fillRect(c, 0, 1, 4);
  }
  return createImageBitmap(canvas, { premultiplyAlpha: 'premultiply' });
}

export class Fog {
  /** fog.x */
  x = 0;
  /** bSys.x_fog */
  private reach = 0;
  private moveTo = 0;
  private gradient = new Uint32Array(4);
  private solid = new Uint32Array(4);

  constructor(image: AtlasImage, page: number, stageId: number) {
    const [u0, v0, u1, v1, layer] = image.uv;
    const half = 0.5 / page;
    packRegion(this.gradient, 0, [u0 + half, v0 + half, u1 - half, v1 - half], layer);
    // dernière colonne (opaque), étirée pour le noir
    packRegion(this.solid, 0, [u1 - half * 2, v0 + half, u1 - half, v1 - half], layer);
    if (REVEALED.has(stageId)) this.reach = 3600;
  }

  /** Unité alliée en x (CharacterBase : x_fog = max(x_fog, x)). */
  ally(x: number) { if (x > this.reach) this.reach = x; }

  /** fogUpdate, une fois par pas de simulation. */
  step() {
    if (this.reach > FOG_DISTANCE + this.x) this.moveTo = this.reach;
    if (this.moveTo > FOG_DISTANCE + this.x) this.x = Math.min(this.x + 10 * FF, this.moveTo - FOG_DISTANCE + 10);
  }

  /** isInsideFog : pas d'ordre ni de sort ici. */
  inside(x: number) { return x > this.x + NO_ORDER; }

  /** Au-dessus des unités, effets et chiffres (contFOG), sur toute la hauteur visible. */
  draw(r: InstancedRenderer, viewRight: number, top: number, bottom: number) {
    const edge = this.x + EDGE;
    if (edge > viewRight) return;
    const h = bottom - top;
    this.quad(r, this.gradient, edge, top, GRADIENT, h);
    const solidX = edge + GRADIENT;
    if (solidX < viewRight) this.quad(r, this.solid, solidX, top, viewRight - solidX + 10, h);
  }

  private quad(r: InstancedRenderer, p: Uint32Array, x: number, y: number, w: number, h: number) {
    const o = r.alloc(1) * 10;
    const f32 = r.f32, u32 = r.u32;
    f32[o] = w; f32[o + 1] = 0; f32[o + 2] = 0; f32[o + 3] = h; f32[o + 4] = x; f32[o + 5] = y;
    u32[o + 6] = p[0]; u32[o + 7] = p[1]; u32[o + 8] = p[2]; u32[o + 9] = p[3];
  }
}
