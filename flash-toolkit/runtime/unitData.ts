// Chargement à la demande des unités, effets et décors (produits par la commande « atlas »
// de flash-toolkit, ou par un outil propre au jeu). Chaque symbole a son JSON (animations) et ses planches ;
// on ne télécharge que ceux du niveau, puis on range les planches dans des pages de
// PAGE × PAGE (couches d'un tableau de textures) : tout reste dessiné en un seul appel.
// Tout est converti en tableaux typés pour que la boucle de rendu ne crée aucun objet.

export interface AnimRange {
  start: number;
  length: number;
  loop: boolean;
}

/** Nombre de valeurs par instance dans le fichier JSON. */
export const INST_STRIDE = 15;
// Index des champs dans une instance
export const I_REGION = 0, I_A = 1, I_B = 2, I_C = 3, I_D = 4, I_TX = 5, I_TY = 6;
export const I_MUL = 7, I_ADD = 11, I_NEXT = 14;

/** Taille d'une page de texture par défaut (supportée par tous les GPU WebGL2). */
export const PAGE = 2048;

/** Rectangle (x0, y0, x1, y1) dans le repère de l'unité, dessin tourné vers la gauche. */
export type Box = [number, number, number, number];

export interface UnitAnimData {
  name: string;
  anims: Record<string, AnimRange>;
  frameStart: Uint32Array;
  frameCount: Uint16Array;
  /** Instances à plat, INST_STRIDE flottants chacune. */
  inst: Float32Array;
  /**
   * Partie « fixe » de chaque instance, déjà encodée au format GPU (4 mots de 32 bits) :
   * uv0 (u|v<<16), uv1, couleur multipliée RGBA8, couleur ajoutée RGB8 + page.
   */
  packed: Uint32Array;
  /** Boîte du corps (cible des coups), prise à la 1re image qui en a une. */
  body: Box;
  /** Zone de frappe au repos : sert à décider quand attaquer. */
  reach: Box;
  /** Zone de frappe image par image (null si absente) : sert à appliquer les coups. */
  hitBoxes: (Box | null)[];
}

export interface AtlasImage {
  /** u0, v0, u1, v1, page */
  uv: number[];
  width: number;
  height: number;
}

/** Décor d'un niveau (BackgroundMgr) : sol, fond, animations d'ambiance. */
/** Calque d'un décor en calques : y du haut, défilement (0 = fixe à l'écran, 1 = suit le monde), prolongement. */
export type BackgroundLayer = AtlasImage & { y: number; parallax: number; fill?: 'top' | 'bottom' };
export interface BackgroundData {
  ground: AtlasImage & { y: number };
  back: AtlasImage & { y: number };
  /** décor en calques (du plus loin au plus proche) : remplace alors le fond et le sol */
  layers?: BackgroundLayer[];
  decor: { symbol: string; m: number[] }[];
  backDecor: { symbol: string; m: number[] }[];
}

/**
 * Texture compressée pour la carte graphique (KTX2 en BC7, produit par
 * flash-toolkit/tools/compress-textures.py) : 5 niveaux de mipmap, alpha prémultiplié,
 * taille complétée à un multiple de 64 (pw × ph) ; width × height est la taille de l'image.
 */
export interface Bc7Texture { kind: 'bc7'; width: number; height: number; pw: number; ph: number; levels: Uint8Array[] }
/** Image d'une planche : décodée (RGBA) ou compressée (BC7). */
export type TextureSource = ImageBitmap | Bc7Texture;
export const isBc7 = (t: TextureSource): t is Bc7Texture => (t as Bc7Texture).kind === 'bc7';

/**
 * Planche placée dans une page de texture. Les pages 0 .. compressedLayers - 1 sont en BC7,
 * les suivantes en RGBA (planches sans version compressée, images générées).
 */
export interface PlacedSheet { bitmap?: ImageBitmap; bc7?: Bc7Texture; layer: number; x: number; y: number }

export interface UnitAtlas {
  fps: number;
  /** Taille des pages de texture (PAGE × PAGE par défaut ; plus grandes pour les assets HD). */
  page: number;
  /** Nombre de pages (couches du tableau de textures) et planches à y copier. */
  layers: number;
  sheets: PlacedSheet[];
  /** Pages en BC7 (les premières) ; 0 sans textures compressées. */
  compressedLayers: number;
  /** Taille des pages RGBA (égale à page, sauf quand elles ne contiennent que les images générées). */
  rgbaPage: number;
  units: Map<string, UnitAnimData>;
  background: BackgroundData | null;
  /** images générées au chargement (ex. glyphes des chiffres de dégâts), dans l'ordre donné */
  extras: AtlasImage[];
}

interface UnitJson {
  fps: number;
  sheets: { file: string; width: number; height: number }[];
  /** planche, x, y, largeur, hauteur (pixels dans la planche) */
  regions: number[][];
  anims: Record<string, AnimRange>;
  frameStart: number[];
  frameCount: number[];
  inst: number[];
  boxBody: (Box | null)[];
  boxHit: (Box | null)[];
}

interface BgJson {
  /** scale : échelle de l'image (version HD) ; elle est affichée à sa taille d'origine */
  ground?: { file: string; y: number; scale?: number };
  back?: { file: string; y: number; scale?: number };
  /** décor en calques, du plus loin au plus proche (à la place de ground et back) */
  layers?: { file: string; y: number; scale?: number; parallax: number; fill?: 'top' | 'bottom' }[];
  decor: { symbol: string; m: number[] }[];
  backDecor: { symbol: string; m: number[] }[];
}

/**
 * Dossiers des assets sous la base : planches des symboles ("units" par défaut) et décors de
 * bataille ("bg"). Avec spriteIndex, les symboles sont rangés en sous-dossiers par type :
 * <units>/index.json donne le sous-dossier de chacun ({ "goblin_mc": "units", … }).
 */
export const assetDirs = { units: 'units', backgrounds: 'bg', spriteIndex: false };
let spriteFolders: Promise<Record<string, string>> | null = null;
/** Sous-dossier d'un symbole (avec la barre finale), ou '' s'ils sont tous à plat. */
function spriteFolder(base: string, name: string): Promise<string> {
  if (!assetDirs.spriteIndex) return Promise.resolve('');
  spriteFolders ??= loadJson<Record<string, string>>(`${base}/${assetDirs.units}/index.json`).catch(() => { spriteFolders = null; return {}; });
  return spriteFolders.then((m) => (m[name] ? `${m[name]}/` : ''));
}

const KTX2_ID = [0xab, 0x4b, 0x54, 0x58, 0x20, 0x32, 0x30, 0xbb, 0x0d, 0x0a, 0x1a, 0x0a];
const VK_FORMAT_BC7_UNORM_BLOCK = 145;
/** Décompression zlib (supercompression KTX2 n° 3), native dans les navigateurs. */
async function inflate(data: Uint8Array<ArrayBuffer>): Promise<Uint8Array> {
  const stream = new Blob([data]).stream().pipeThrough(new DecompressionStream('deflate'));
  return new Uint8Array(await new Response(stream).arrayBuffer());
}
/** Lit un KTX2 en BC7 ; null si ce n'en est pas un. */
async function parseKtx2(buf: ArrayBuffer): Promise<Bc7Texture | null> {
  const b = new Uint8Array(buf);
  if (b.length < 80 || KTX2_ID.some((v, i) => b[i] !== v)) return null;
  const v = new DataView(buf);
  const u32 = (o: number) => v.getUint32(o, true);
  const u64 = (o: number) => Number(v.getBigUint64(o, true));
  const format = u32(12), pw = u32(20), ph = u32(24), levelCount = u32(40), scheme = u32(44);
  if (format !== VK_FORMAT_BC7_UNORM_BLOCK || (scheme !== 0 && scheme !== 3)) return null;
  // données clé/valeur : « ew5.size » = taille de l'image avant complétion
  let width = pw, height = ph;
  const kvdOff = u32(56), kvdLen = u32(60);
  for (let o = kvdOff; o < kvdOff + kvdLen;) {
    const len = u32(o);
    const kv = new TextDecoder().decode(b.subarray(o + 4, o + 4 + len)).split('\0');
    if (kv[0] === 'ew5.size') [width, height] = kv[1].split(' ').map(Number);
    o += 4 + len + (-(4 + len) & 3);
  }
  const levels = await Promise.all(Array.from({ length: Math.max(1, levelCount) }, (_, n) => {
    const at = 80 + n * 24, data = b.subarray(u64(at), u64(at) + u64(at + 8));
    return scheme === 3 ? inflate(data) : Promise.resolve(data);
  }));
  return { kind: 'bc7', width, height, pw, ph, levels };
}
/**
 * Planche ou image de décor, selon son extension : .ktx2 → texture compressée BC7 (version HD,
 * la carte graphique doit lire le BC7 : InstancedRenderer.supportsBc7), sinon image décodée.
 */
export async function loadTexture(url: string): Promise<TextureSource> {
  if (!url.endsWith('.ktx2')) return loadImage(url);
  const res = await fetch(url);
  const t = res.ok ? await parseKtx2(await res.arrayBuffer()) : null;
  if (!t) throw new Error(`Texture introuvable ou illisible : ${url}`);
  return t;
}
const textureBytes = (t: TextureSource) => (isBc7(t) ? t.levels.reduce((n, l) => n + l.length, 0) : t.width * t.height * 4);

export async function loadImage(url: string): Promise<ImageBitmap> {
  const res = await fetch(url);
  if (!res.ok) throw new Error(`Image introuvable : ${url}`);
  // Alpha prémultiplié dès le décodage : pour une ImageBitmap, WebGL ignore
  // UNPACK_PREMULTIPLY_ALPHA_WEBGL, c'est donc ici qu'il faut le demander.
  return createImageBitmap(await res.blob(), { premultiplyAlpha: 'premultiply', colorSpaceConversion: 'none' });
}

async function loadJson<T>(url: string): Promise<T> {
  const res = await fetch(url);
  if (!res.ok) throw new Error(`Fichier introuvable : ${url}`);
  return res.json();
}

// --- Cache des planches d'unités ---------------------------------------------------------
// Les planches déjà décodées sont gardées d'une bataille à l'autre (l'armée du joueur et les
// effets communs servent à chaque niveau). La mémoire est bornée : au-delà de la limite, les
// planches les plus anciennes qui ne sont pas épinglées sont oubliées.
/** Mémoire maximale des planches gardées (décodée : largeur × hauteur × 4 octets ; BC7 : 4 fois moins). */
const CACHE_LIMIT = 300 * 1024 * 1024;
const images = new Map<string, { image: Promise<TextureSource>; bytes: number }>();
const jsons = new Map<string, Promise<UnitJson | null>>();
let pinned = new Set<string>();
const unitOf = (url: string) => /\/([^/]+?)(?:_\d+)?\.\w+$/.exec(url)?.[1] ?? '';
/** Mémoire occupée par les planches gardées, en octets. */
export const imageCacheBytes = () => { let n = 0; for (const e of images.values()) n += e.bytes; return n; };
function evict(keepAll = true) {
  let total = imageCacheBytes();
  for (const [url, e] of images) {
    if (keepAll && total <= CACHE_LIMIT) break;
    if (pinned.has(unitOf(url))) continue;
    images.delete(url);
    total -= e.bytes;
  }
}
function cachedImage(url: string): Promise<TextureSource> {
  const hit = images.get(url);
  if (hit) { images.delete(url); images.set(url, hit); return hit.image; } // remis en tête : le plus récent
  const entry = { image: loadTexture(url), bytes: 0 };
  images.set(url, entry);
  entry.image.then((im) => { entry.bytes = textureBytes(im); evict(); }, () => { if (images.get(url) === entry) images.delete(url); });
  return entry.image;
}
function cachedUnit(base: string, name: string): Promise<UnitJson | null> {
  let p = jsons.get(name);
  if (!p) {
    // les planches sont rangées à côté de leur notice : leur chemin part du dossier du symbole
    p = spriteFolder(base, name)
      .then((dir) => loadJson<UnitJson>(`${base}/${assetDirs.units}/${dir}${name}.json`).then((u) => {
        if (dir) for (const s of u.sheets) s.file = dir + s.file;
        return u;
      }))
      .catch(() => { jsons.delete(name); return null; });
    jsons.set(name, p);
  }
  return p;
}
/** Symboles toujours gardés (l'armée du joueur) ; les autres peuvent être oubliés. */
export function pinUnits(symbols: Iterable<string>) { pinned = new Set(symbols); }
/** Oublie toutes les planches qui ne sont pas épinglées (fin d'une bataille). */
export function releaseUnpinned() { evict(false); }
/** Charge et décode à l'avance les planches de ces symboles. */
export async function warmUnits(base: string, symbols: string[]) {
  await Promise.all(symbols.map(async (n) => {
    const u = await cachedUnit(base, n);
    await Promise.all((u?.sheets ?? []).map((s) => cachedImage(`${base}/${assetDirs.units}/${s.file}`).catch(() => {})));
  }));
}

/**
 * Range des rectangles (planches) dans des pages PAGE × PAGE, méthode « skyline » :
 * chaque page garde la hauteur déjà remplie de chaque bande verticale, et chaque planche
 * (des plus hautes aux plus basses) va au point le plus bas où elle tient.
 * Renvoie pour chacun { layer, x, y } et le nombre de pages.
 */
function packPages(rects: { w: number; h: number }[], PAGE: number) {
  const order = rects.map((_, i) => i).sort((p, q) => rects[q].h - rects[p].h || rects[q].w - rects[p].w);
  const pos: { layer: number; x: number; y: number }[] = new Array(rects.length);
  // skyline d'une page : segments contigus { x, w, y } couvrant 0..PAGE
  const pages: { x: number; w: number; y: number }[][] = [];
  const place = (sky: { x: number; w: number; y: number }[], w: number, h: number) => {
    let best = -1, bestY = Infinity, bestX = 0;
    for (let k = 0; k < sky.length; k++) {
      const x = sky[k].x;
      if (x + w > PAGE) break;
      let y = 0;
      for (let j = k; j < sky.length && sky[j].x < x + w; j++) y = Math.max(y, sky[j].y);
      if (y + h <= PAGE && y < bestY) { best = k; bestY = y; bestX = x; }
    }
    if (best < 0) return null;
    // remplace les segments couverts par [bestX, bestX + w) à la hauteur bestY + h
    const next: { x: number; w: number; y: number }[] = [];
    for (const seg of sky) {
      const s0 = seg.x, s1 = seg.x + seg.w;
      if (s1 <= bestX || s0 >= bestX + w) { next.push(seg); continue; }
      if (s0 < bestX) next.push({ x: s0, w: bestX - s0, y: seg.y });
      if (s1 > bestX + w) next.push({ x: bestX + w, w: s1 - bestX - w, y: seg.y });
    }
    next.push({ x: bestX, w, y: bestY + h });
    next.sort((p, q) => p.x - q.x);
    sky.length = 0;
    sky.push(...next);
    return { x: bestX, y: bestY };
  };
  for (const i of order) {
    const { w, h } = rects[i];
    let done = false;
    for (let p = 0; p < pages.length && !done; p++) {
      const at = place(pages[p], w, h);
      if (at) { pos[i] = { layer: p, ...at }; done = true; }
    }
    if (!done) {
      const sky = [{ x: 0, w: PAGE, y: 0 }];
      pages.push(sky);
      pos[i] = { layer: pages.length - 1, ...place(sky, w, h)! };
    }
  }
  return { pos, layers: Math.max(1, pages.length) };
}

/**
 * Charge les symboles demandés (unités, effets, animations de décor) et le décor du niveau.
 * Les symboles absents sont ignorés avec un avertissement.
 */
/** onProgress : avancement du chargement, de 0 à 1 (fichiers des symboles, puis planches). */
export async function loadUnitAtlas(base: string, symbols: string[], background?: string, extra: ImageBitmap[] = [], page = PAGE, onProgress?: (p: number) => void): Promise<UnitAtlas> {
  const PAGE = page;
  const names = [...new Set(symbols)];
  const jsons = await Promise.all(names.map(async (n) => {
    const u = await cachedUnit(base, n);
    if (!u) console.warn(`Symbole non extrait : ${n}`);
    return u;
  }));
  const bg = background ? await loadJson<BgJson>(`${base}/${assetDirs.backgrounds}/${background}.json`) : null;
  if (bg) {
    for (const d of [...bg.decor, ...bg.backDecor]) {
      if (!names.includes(d.symbol)) { names.push(d.symbol); jsons.push(await cachedUnit(base, d.symbol)); }
    }
  }

  // Toutes les planches : celles des symboles, les images du décor, puis les images générées
  const sheetFiles: { url: string }[] = [];
  const sheetOf: number[][] = jsons.map((j) => (j?.sheets ?? []).map((s) => sheetFiles.push({ url: `${base}/${assetDirs.units}/${s.file}` }) - 1));
  /** images du décor : sol et fond, ou ses calques */
  const bgParts = bg ? bg.layers ?? [bg.ground!, bg.back!] : [];
  const bgSheet = bgParts.map((g) => sheetFiles.push({ url: `${base}/${assetDirs.backgrounds}/${g.file}` }) - 1);
  const extraSheet = extra.map(() => sheetFiles.push({ url: '' }) - 1);
  let done = 0;
  onProgress?.(0.1);
  const textures: TextureSource[] = await Promise.all(sheetFiles.map((s, i) => (s.url ? (bgSheet.includes(i) ? loadTexture(s.url) : cachedImage(s.url)) : Promise.resolve(extra[extraSheet.indexOf(i)]))
    .then((b) => { onProgress?.(0.1 + 0.9 * (++done / sheetFiles.length)); return b; })));

  // Rangement : les textures BC7 dans leurs pages (alignées sur 64 px, comme leurs tailles),
  // les images décodées dans des pages RGBA à part, numérotées après.
  const bc7 = textures.map((t, i) => (isBc7(t) ? i : -1)).filter((i) => i >= 0);
  const rgba = textures.map((t, i) => (isBc7(t) ? -1 : i)).filter((i) => i >= 0);
  const packedBc7 = packPages(bc7.map((i) => { const t = textures[i] as Bc7Texture; return { w: t.pw, h: t.ph }; }), PAGE);
  const compressedLayers = bc7.length ? packedBc7.layers : 0;
  // pages RGBA de la taille normale s'il y a des planches, sinon juste assez pour les images générées
  const onlyExtras = rgba.every((i) => extraSheet.includes(i));
  let rgbaPage = PAGE;
  if (onlyExtras) {
    rgbaPage = 256;
    for (const i of rgba) while (rgbaPage < Math.max(textures[i].width, textures[i].height) && rgbaPage < PAGE) rgbaPage *= 2;
  }
  const packedRgba = packPages(rgba.map((i) => ({ w: textures[i].width, h: textures[i].height })), rgbaPage);
  const pos: { layer: number; x: number; y: number; page: number }[] = new Array(textures.length);
  bc7.forEach((i, k) => { pos[i] = { ...packedBc7.pos[k], page: PAGE }; });
  rgba.forEach((i, k) => { const p = packedRgba.pos[k]; pos[i] = { ...p, layer: compressedLayers + p.layer, page: rgbaPage }; });
  const layers = compressedLayers + (rgba.length ? packedRgba.layers : 0);

  const units = new Map<string, UnitAnimData>();
  let fps = 22;
  jsons.forEach((u, k) => {
    if (!u) return;
    fps = u.fps;
    // région (pixels dans sa planche) → UV dans sa page
    const uv = u.regions.map(([sheet, x, y, w, h]) => {
      const p = pos[sheetOf[k][sheet]], P = p.page;
      return [(p.x + x) / P, (p.y + y) / P, (p.x + x + w) / P, (p.y + y + h) / P, p.layer];
    });
    const inst = Float32Array.from(u.inst);
    units.set(names[k], {
      name: names[k],
      anims: u.anims,
      frameStart: Uint32Array.from(u.frameStart),
      frameCount: Uint16Array.from(u.frameCount),
      inst,
      packed: packInstances(inst, uv),
      body: u.boxBody.find((b) => b) ?? [-20, -50, 20, 0],
      reach: u.boxHit.find((b) => b) ?? [-40, -50, 0, 0],
      hitBoxes: u.boxHit,
    });
  });

  let background_: BackgroundData | null = null;
  if (bg) {
    const img = (n: number): AtlasImage => {
      const p = pos[bgSheet[n]], im = textures[bgSheet[n]], scale = bgParts[n].scale ?? 1, P = p.page;
      return { uv: [p.x / P, p.y / P, (p.x + im.width) / P, (p.y + im.height) / P, p.layer], width: im.width / scale, height: im.height / scale };
    };
    const layers = bg.layers?.map((l, n): BackgroundLayer => ({ ...img(n), y: l.y, parallax: l.parallax, fill: l.fill }));
    // décor en calques : le premier et le dernier tiennent lieu de fond et de sol
    const last = bgParts.length - 1;
    background_ = { ground: { ...img(layers ? last : 0), y: bgParts[layers ? last : 0].y }, back: { ...img(layers ? 0 : 1), y: bgParts[layers ? 0 : 1].y }, layers, decor: bg.decor, backDecor: bg.backDecor };
  }
  const extras = extra.map((im, n): AtlasImage => {
    const p = pos[extraSheet[n]], P = p.page;
    return { uv: [p.x / P, p.y / P, (p.x + im.width) / P, (p.y + im.height) / P, p.layer], width: im.width, height: im.height };
  });
  return {
    fps, page, layers, units, background: background_, extras, compressedLayers, rgbaPage,
    sheets: textures.map((t, i) => ({ ...(isBc7(t) ? { bc7: t } : { bitmap: t }), layer: pos[i].layer, x: pos[i].x, y: pos[i].y })),
  };
}

const u8 = (v: number) => Math.max(0, Math.min(255, Math.round(v * 255)));
const u16 = (v: number) => Math.max(0, Math.min(65535, Math.round(v * 65535)));

/** Encode uv / couleurs / page d'une région au format du tampon d'instances. */
export function packRegion(out: Uint32Array, o: number, uv: ArrayLike<number>, layer: number, mul = [1, 1, 1, 1], add = [0, 0, 0]) {
  out[o] = (u16(uv[0]) | (u16(uv[1]) << 16)) >>> 0;
  out[o + 1] = (u16(uv[2]) | (u16(uv[3]) << 16)) >>> 0;
  out[o + 2] = (u8(mul[0]) | (u8(mul[1]) << 8) | (u8(mul[2]) << 16) | (u8(mul[3]) << 24)) >>> 0;
  out[o + 3] = (u8(add[0]) | (u8(add[1]) << 8) | (u8(add[2]) << 16) | (layer << 24)) >>> 0;
}

function packInstances(inst: Float32Array, regions: number[][]): Uint32Array {
  const n = inst.length / INST_STRIDE;
  const out = new Uint32Array(n * 4);
  for (let k = 0; k < n; k++) {
    const p = k * INST_STRIDE, r = regions[inst[p + I_REGION]];
    packRegion(out, k * 4, r, r[4],
      [inst[p + I_MUL], inst[p + I_MUL + 1], inst[p + I_MUL + 2], inst[p + I_MUL + 3]],
      [inst[p + I_ADD], inst[p + I_ADD + 1], inst[p + I_ADD + 2]]);
  }
  return out;
}
