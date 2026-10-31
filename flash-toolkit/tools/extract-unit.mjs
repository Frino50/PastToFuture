// Extrait des unités / effets d'un jeu Flash vers un format « pièces + matrices » très léger,
// chargeable à la demande :
//   - chaque forme (pose ou morceau) est dessinée UNE fois dans une petite planche PNG
//     propre au symbole (public/assets/units/<symbole>_<n>.png) ;
//   - chaque image d'animation n'est qu'une liste d'instances (forme + matrice + couleur)
//     (public/assets/units/<symbole>.json).
// Le jeu ne télécharge que les symboles utiles au niveau et range lui-même les planches
// dans les pages du tableau de textures (src/engine/unitData.ts).
//
// Usage : cli.mjs <jeu> atlas                       (tous les symboles de config.atlas.symbols)
//         cli.mjs <jeu> atlas goblin_mc spell_fire_mc@0.5 forest_decor:5208
//   symbole@0.5  : rastériser à une autre échelle (effets flous → demi-résolution)
//   alias:id     : sprite sans nom de classe (ex. animation d'un décor), enregistré sous « alias »
//         cli.mjs <jeu> atlas --hd                  (version HD : échelles × config.hd.atlasScale,
//                                                    pages config.hd.page, sortie dans les assets HD)
// Config : atlas.boxes (instances nommées servant de boîtes de corps / frappe : liste de noms,
//          ou { nomDansLeSwf: cléDuJson } quand le jeu les nomme autrement, ex. EW4 bodyBox → boxBody),
//          atlas.looping (étiquettes d'animation qui bouclent)
import fs from 'node:fs';
import path from 'node:path';
import { execFileSync } from 'node:child_process';
import { PNG } from 'pngjs';
import { ASSETS, CACHE, FFDEC, HD_ASSETS, SWF, config, loadModel, loadSymbols } from './context.mjs';

const HD = process.argv.includes('--hd');
const OUT_DIR = path.join(HD ? HD_ASSETS : ASSETS, 'units');
// Version fidèle : à l'échelle 1:1 du jeu. Version HD : les formes vectorielles sont
// redessinées plus grand (net à l'écran quand la bataille est agrandie).
const ZOOM = 1;
const HD_SCALE = HD ? config.hd?.atlasScale ?? 2 : 1;
/** Taille maximale d'une planche (= d'une page de texture : 2048 supporté par tous les GPU WebGL2). */
const PAGE = HD ? config.hd?.page ?? 4096 : 2048;
const PAD = 2; // marge autour de chaque forme (évite les fuites de pixels au filtrage)
/** Largeur de base des planches : 4 colonnes par page, rangement presque sans perte. */
const COLUMN = PAGE / 4;

// Animations qui bouclent ; les autres s'arrêtent sur leur dernière image.
const LOOPING = new Set(config.atlas?.looping ?? []);
/** Instances nommées qui ne sont pas dessinées : boîtes de corps et de frappe (rectangle gardé). */
const BOX_KEYS = Array.isArray(config.atlas?.boxes ?? [])
  ? Object.fromEntries((config.atlas?.boxes ?? []).map((n) => [n, n]))
  : config.atlas.boxes;
const BOXES = new Set(Object.keys(BOX_KEYS));

// --- Arguments ------------------------------------------------------------------------
const symbols = loadSymbols();
const args = process.argv.slice(2).filter((a) => a !== '--hd');
const targets = (args.length ? args : config.atlas?.symbols ?? []).map((a) => {
  const [spec, z] = a.split('@');
  const zoom = (z ? Number(z) : ZOOM) * HD_SCALE;
  if (spec.includes(':')) {
    const [name, id] = spec.split(':');
    return { name, id: Number(id), zoom };
  }
  return { name: spec, id: symbols[spec], zoom };
});
if (!targets.length) {
  console.error('Aucun symbole : config.atlas.symbols est vide, ou donne-les en argument (symbole[@échelle]|alias:id).');
  process.exit(1);
}
fs.mkdirSync(OUT_DIR, { recursive: true });
fs.mkdirSync(CACHE, { recursive: true });

const model = await loadModel();

// --- Maths des matrices Flash ---------------------------------------------------------
// Point : x' = a*x + c*y + tx ; y' = b*x + d*y + ty
const IDENT = { a: 1, b: 0, c: 0, d: 1, tx: 0, ty: 0 };
const mul = (p, k) => ({
  a: p.a * k.a + p.c * k.b,
  b: p.b * k.a + p.d * k.b,
  c: p.a * k.c + p.c * k.d,
  d: p.b * k.c + p.d * k.d,
  tx: p.a * k.tx + p.c * k.ty + p.tx,
  ty: p.b * k.tx + p.d * k.ty + p.ty,
});
const NOCOLOR = { rm: 1, gm: 1, bm: 1, am: 1, ra: 0, ga: 0, ba: 0, aa: 0 };
// Couleur enfant puis parent : (x*cm + ca)*pm + pa
const mulColor = (p, k) => ({
  rm: k.rm * p.rm, gm: k.gm * p.gm, bm: k.bm * p.bm, am: k.am * p.am,
  ra: k.ra * p.rm + p.ra, ga: k.ga * p.gm + p.ga, ba: k.ba * p.bm + p.ba, aa: k.aa * p.am + p.aa,
});

// --- Timeline : liste d'affichage à chaque image ---------------------------------------
const timelineCache = new Map();
function timeline(spriteId) {
  if (timelineCache.has(spriteId)) return timelineCache.get(spriteId);
  const sprite = model.sprites[spriteId];
  const frames = [];
  const labels = [];
  const list = new Map(); // profondeur -> instance
  for (const t of sprite.tags) {
    if (t.t === 'FrameLabel') labels.push({ name: t.label, frame: frames.length });
    else if (t.t === 'ShowFrame') frames.push(new Map([...list].map(([k, v]) => [k, { ...v }])));
    else if (t.t.startsWith('RemoveObject')) list.delete(t.dp);
    else if (t.t.startsWith('PlaceObject')) {
      const prev = list.get(t.dp);
      if (!t.mv || !prev) {
        list.set(t.dp, { ch: t.ch, m: t.m ?? IDENT, cx: t.cx ?? NOCOLOR, nm: t.nm, clip: t.clip, placed: frames.length });
      } else {
        const inst = { ...prev };
        if (t.ch !== undefined && t.ch !== prev.ch) { inst.ch = t.ch; inst.placed = frames.length; }
        if (t.m) inst.m = t.m;
        if (t.cx) inst.cx = t.cx;
        if (t.nm) inst.nm = t.nm;
        list.set(t.dp, inst);
      }
    }
  }
  const res = { frames, labels };
  timelineCache.set(spriteId, res);
  return res;
}

let maskWarnings = 0;
// Aplatit récursivement une image : sortie = [{ shape, m, cx, key }]
function flatten(spriteId, localFrame, M, C, keyPrefix, out, boxes) {
  const tl = timeline(spriteId);
  const frame = tl.frames[Math.min(localFrame, tl.frames.length - 1)] ?? new Map();
  const depths = [...frame.keys()].sort((x, y) => x - y);
  for (const dp of depths) {
    const inst = frame.get(dp);
    if (inst.clip) { maskWarnings++; continue; } // masques : non gérés
    const m = mul(M, inst.m);
    const cx = mulColor(C, inst.cx);
    const key = keyPrefix + '/' + dp;
    if (BOXES.has(inst.nm)) {
      // Boîtes de collision invisibles : on garde juste leur rectangle (sprite 5 = carré 50x50)
      if (boxes) boxes[inst.nm] = rectOf(m, { x0: 0, y0: 0, x1: 50, y1: 50 });
      continue;
    }
    if (model.sprites[inst.ch]) {
      const child = timeline(inst.ch);
      const n = child.frames.length || 1;
      flatten(inst.ch, (localFrame - inst.placed) % n, m, cx, key, out, null);
    } else if (model.shapes[inst.ch]) {
      if (cx.am <= 0.001 && cx.aa <= 0) continue;
      out.push({ shape: inst.ch, m, cx, key });
    }
  }
}
function rectOf(m, b) {
  const xs = [], ys = [];
  for (const [x, y] of [[b.x0, b.y0], [b.x1, b.y0], [b.x0, b.y1], [b.x1, b.y1]]) {
    xs.push(m.a * x + m.c * y + m.tx); ys.push(m.b * x + m.d * y + m.ty);
  }
  return [Math.min(...xs), Math.min(...ys), Math.max(...xs), Math.max(...ys)].map((v) => +v.toFixed(1));
}

// --- 1. Aplatir chaque symbole ----------------------------------------------------------
const units = [];
for (const t of targets) {
  // une forme seule (ex. morceau de barre de vie) : sprite virtuel d'une image qui la contient
  if (!model.sprites[t.id] && model.shapes[t.id]) {
    const vid = 1_000_000 + t.id;
    model.sprites[vid] = { frameCount: 1, tags: [{ t: 'PlaceObject2', ch: t.id, dp: 1, m: IDENT }, { t: 'ShowFrame' }] };
    t.id = vid;
  }
  if (!model.sprites[t.id]) throw new Error(`Symbole introuvable : ${t.name}`);
  const tl = timeline(t.id);
  const frames = [];
  const boxes = [];
  for (let f = 0; f < tl.frames.length; f++) {
    const out = [], bx = {};
    flatten(t.id, f, IDENT, NOCOLOR, '', out, bx);
    frames.push(out);
    boxes.push(bx);
  }
  units.push({ ...t, frames, boxes, labels: tl.labels });
}
if (maskWarnings) console.warn(`(${maskWarnings} masques ignorés)`);

// --- 2. Rastériser les formes avec ffdec (avec cache, un dossier par échelle) ----------
const needByZoom = new Map();
for (const u of units) for (const f of u.frames) for (const o of f) {
  if (!needByZoom.has(u.zoom)) needByZoom.set(u.zoom, new Set());
  needByZoom.get(u.zoom).add(o.shape);
}
const shapeDir = (zoom) => path.join(CACHE, `shapes_z${zoom}`);
function rasterize(zoom, shapes) {
  const missing = [...shapes].filter((s) => !fs.existsSync(path.join(shapeDir(zoom), `${s}.png`)));
  if (!missing.length) return;
  console.log(`Rastérisation de ${missing.length} formes (échelle ${zoom})…`);
  const tmp = path.join(CACHE, 'tmp_export');
  fs.rmSync(tmp, { recursive: true, force: true });
  execFileSync('java', ['-Xmx1100m', '-jar', FFDEC,
    '-format', 'shape:png', '-zoom', String(zoom), '-selectid', missing.join(','),
    '-export', 'shape', tmp, SWF], { stdio: 'ignore' });
  fs.mkdirSync(shapeDir(zoom), { recursive: true });
  const src = fs.existsSync(path.join(tmp, 'shapes')) ? path.join(tmp, 'shapes') : tmp;
  for (const f of fs.readdirSync(src)) if (f.endsWith('.png')) fs.renameSync(path.join(src, f), path.join(shapeDir(zoom), f));
  fs.rmSync(tmp, { recursive: true, force: true });
}
for (const [zoom, shapes] of needByZoom) rasterize(zoom, shapes);

// --- 2 bis. Version HD : formes à bitmap agrandies par IA ---------------------------------
// Les unités d'EW5 sont surtout des bitmaps posés dans des formes : les rastériser plus grand
// ne fait qu'agrandir ces bitmaps. Pour ces formes (pas les effets en demi-résolution), la
// version à l'échelle d'origine passe par Real-ESRGAN (×4), puis est ramenée exactement à la
// taille de la rastérisation HD (même cadre, mêmes positions). Le vectoriel pur reste tel quel.
const aiDir = (zoom) => path.join(CACHE, `shapes_z${zoom}_ai`);
const aiShapes = new Set();
if (HD && config.hd?.atlasAi !== false) {
  const { upscale4Dir } = await import('./esrgan.mjs');
  const sharp = (await import('sharp')).default;
  for (const [zoom, shapes] of needByZoom) {
    const base = zoom / HD_SCALE;
    if (base < 0.75) continue;
    const withBitmap = [...shapes].filter((s) => model.shapes[s]?.bitmaps?.length);
    for (const s of withBitmap) aiShapes.add(`${zoom}/${s}`);
    const missing = withBitmap.filter((s) => !fs.existsSync(path.join(aiDir(zoom), `${s}.png`)));
    if (!missing.length) continue;
    rasterize(base, missing);
    console.log(`IA : ${missing.length} formes à bitmap (échelle ${base} → ${zoom}, Real-ESRGAN)…`);
    const tmpIn = path.join(CACHE, 'tmp_ai_in'), tmpOut = path.join(CACHE, 'tmp_ai_out');
    for (const d of [tmpIn, tmpOut]) fs.rmSync(d, { recursive: true, force: true });
    fs.mkdirSync(tmpIn, { recursive: true });
    for (const s of missing) fs.copyFileSync(path.join(shapeDir(base), `${s}.png`), path.join(tmpIn, `${s}.png`));
    await upscale4Dir(tmpIn, tmpOut);
    fs.mkdirSync(aiDir(zoom), { recursive: true });
    for (const s of missing) {
      const { width, height } = await sharp(path.join(shapeDir(zoom), `${s}.png`)).metadata();
      await sharp(path.join(tmpOut, `${s}.png`)).resize(width, height, { fit: 'fill', kernel: 'lanczos3' }).png().toFile(path.join(aiDir(zoom), `${s}.png`));
    }
    for (const d of [tmpIn, tmpOut]) fs.rmSync(d, { recursive: true, force: true });
  }
}

// Rogner les bords transparents (les boîtes des formes Flash sont souvent larges)
function trim(png) {
  let x0 = png.width, y0 = png.height, x1 = -1, y1 = -1;
  for (let y = 0; y < png.height; y++) for (let x = 0; x < png.width; x++) {
    if (png.data[(y * png.width + x) * 4 + 3] > 2) {
      if (x < x0) x0 = x; if (x > x1) x1 = x; if (y < y0) y0 = y; if (y > y1) y1 = y;
    }
  }
  if (x1 < 0) { x0 = y0 = 0; x1 = y1 = 0; }
  const w = x1 - x0 + 1, h = y1 - y0 + 1;
  const crop = new PNG({ width: w, height: h });
  PNG.bitblt(png, crop, x0, y0, w, h, 0, 0);
  return { png: crop, x: x0, y: y0 };
}
const trimCache = new Map();
function shapeImage(id, zoom) {
  const k = `${zoom}/${id}`;
  const dir = aiShapes.has(k) ? aiDir(zoom) : shapeDir(zoom);
  if (!trimCache.has(k)) trimCache.set(k, trim(PNG.sync.read(fs.readFileSync(path.join(dir, `${id}.png`)))));
  return trimCache.get(k);
}

/**
 * Range des images (avec marge) en étagères dans des planches d'au plus PAGE × PAGE.
 * Renvoie les planches { width, height, items } ; chaque image reçoit sheet, x, y.
 */
export function packSheets(images) {
  images.sort((p, q) => q.png.height - p.png.height || q.png.width - p.png.width);
  const area = images.reduce((s, im) => s + (im.png.width + PAD * 2) * (im.png.height + PAD * 2), 0);
  const maxW = Math.max(...images.map((im) => im.png.width + PAD * 2));
  // largeur : colonnes de COLUMN px (les planches s'empilent sans trous dans les pages),
  // élargie seulement si une image est plus large
  void area;
  const width = Math.min(PAGE, Math.ceil(maxW / COLUMN) * COLUMN);
  const sheets = [];
  let cur = null;
  for (const im of images) {
    const w = im.png.width + PAD * 2, h = im.png.height + PAD * 2;
    if (w > PAGE || h > PAGE) throw new Error(`Image trop grande (${w}x${h})`);
    if (cur && cur.x + w > width) { cur.x = 0; cur.y += cur.shelfH; cur.shelfH = 0; }
    if (!cur || cur.y + h > PAGE) { cur = { x: 0, y: 0, shelfH: 0, items: [] }; sheets.push(cur); }
    im.sheet = sheets.length - 1; im.x = cur.x + PAD; im.y = cur.y + PAD;
    cur.x += w; cur.shelfH = Math.max(cur.shelfH, h); cur.items.push(im);
  }
  return sheets.map((s) => ({ width, height: Math.ceil((s.y + s.shelfH) / 4) * 4, items: s.items }));
}

/** Écrit une planche PNG (copie avec extrusion des bords dans la marge). */
export function writeSheet(file, sheet) {
  const out = new PNG({ width: sheet.width, height: sheet.height });
  for (const im of sheet.items) {
    const { width: w, height: h, data } = im.png;
    for (let yy = -PAD; yy < h + PAD; yy++) {
      for (let xx = -PAD; xx < w + PAD; xx++) {
        const sx = Math.min(w - 1, Math.max(0, xx)), sy = Math.min(h - 1, Math.max(0, yy));
        const si = (sy * w + sx) * 4, d = ((im.y + yy) * sheet.width + (im.x + xx)) * 4;
        data.copy(out.data, d, si, si + 4);
      }
    }
  }
  fs.writeFileSync(file, PNG.sync.write(out));
}

// --- 3. Une planche + un JSON par symbole ------------------------------------------------
const r3 = (v) => Math.round(v * 1000) / 1000;
let totalPx = 0, totalKb = 0;
for (const u of units) {
  const shapeIds = [...new Set(u.frames.flatMap((f) => f.map((o) => o.shape)))];
  const images = shapeIds.map((id) => {
    const t = shapeImage(id, u.zoom);
    return { id, png: t.png, trimX: t.x, trimY: t.y };
  });
  const sheets = images.length ? packSheets(images) : [];
  const sheetFiles = sheets.map((s, n) => {
    const file = `${u.name}_${n}.png`;
    writeSheet(path.join(OUT_DIR, file), s);
    totalPx += s.width * s.height;
    totalKb += fs.statSync(path.join(OUT_DIR, file)).size / 1024;
    return { file, width: s.width, height: s.height };
  });
  // Région : planche, position, taille ; + rectangle « quad unité → espace de la forme »
  const regionIndex = new Map();
  const regions = images.map((im, i) => {
    regionIndex.set(im.id, i);
    const b = model.shapes[im.id].bounds;
    return {
      px: [im.sheet, im.x, im.y, im.png.width, im.png.height],
      rect: [b.x0 + im.trimX / u.zoom, b.y0 + im.trimY / u.zoom, im.png.width / u.zoom, im.png.height / u.zoom],
    };
  });

  const anims = {};
  u.labels.forEach((l, i) => {
    if (anims[l.name]) return; // garde la 1re occurrence
    const end = (u.labels[i + 1]?.frame ?? u.frames.length);
    anims[l.name] = { start: l.frame, length: end - l.frame, loop: LOOPING.has(l.name) };
  });
  // Le clip entier (effets, sorts sans étiquettes ; ajouté en dernier pour que les
  // animations étiquetées restent prioritaires dans le calcul de l'image suivante)
  anims.all = { start: 0, length: u.frames.length, loop: false };
  const nextFrame = u.frames.map((_, f) => {
    const a = Object.values(anims).find((a) => f >= a.start && f < a.start + a.length);
    if (!a) return f;
    if (f + 1 < a.start + a.length) return f + 1;
    return a.loop ? a.start : f;
  });
  const frameStart = [], frameCount = [], inst = [];
  let base = 0;
  const bases = u.frames.map((f) => { const b = base; base += f.length; return b; });
  u.frames.forEach((parts, f) => {
    frameStart.push(bases[f]); frameCount.push(parts.length);
    const nf = nextFrame[f];
    const nextParts = u.frames[nf];
    for (const p of parts) {
      const r = regions[regionIndex.get(p.shape)];
      // Cuire le rectangle de la région dans la matrice : quad [0..1]² -> monde de l'unité
      const q = mul(p.m, { a: r.rect[2], b: 0, c: 0, d: r.rect[3], tx: r.rect[0], ty: r.rect[1] });
      const j = nextParts.findIndex((n) => n.key === p.key && n.shape === p.shape);
      const c = p.cx;
      inst.push(regionIndex.get(p.shape), r3(q.a), r3(q.b), r3(q.c), r3(q.d), r3(q.tx), r3(q.ty),
        r3(Math.min(1, c.rm)), r3(Math.min(1, c.gm)), r3(Math.min(1, c.bm)), r3(Math.min(1, c.am)),
        r3(Math.max(0, c.ra)), r3(Math.max(0, c.ga)), r3(Math.max(0, c.ba)),
        j < 0 || nf === f ? -1 : bases[nf] + j);
    }
  });
  fs.writeFileSync(path.join(OUT_DIR, `${u.name}.json`), JSON.stringify({
    fps: model.frameRate, sheets: sheetFiles, regions: regions.map((r) => r.px),
    anims, frameStart, frameCount, inst,
    ...Object.fromEntries(Object.entries(BOX_KEYS).map(([nm, key]) => [key, u.boxes.map((b) => b[nm] ?? null)])),
  }));
  console.log(`${u.name.padEnd(20)} ${u.frames.length} images, ${shapeIds.length} formes, ${sheetFiles.map((s) => `${s.width}×${s.height}`).join(' + ') || '—'}`);
}
console.log(`→ public/assets/units/ : ${units.length} symboles, ${(totalPx * 4 / 1048576).toFixed(0)} Mo de pixels au total, ${totalKb.toFixed(0)} Ko en PNG`);
