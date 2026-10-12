// Versions HD (×4) des images de certains écrans (config.hd.screens), pour la version HD.
// Les bitmaps d'origine font au plus 700 px de large : sur grand écran ils sont flous. Ils
// sont agrandis par Real-ESRGAN (modèle « anime », adapté aux illustrations), à partir des
// images d'origine sans perte (SVG bruts de ffdec dans le cache de « pnpm run ui »).
// Le jeu les affiche à la même taille qu'avant : seule la netteté change.
//   - images seules (ui/img/<bitmap>.avif) : remplacées par leur version ×4 ;
//   - formes mixtes (ui/svg/<forme>.svg, dessin + images) : images intégrées remplacées.
// Une image fournie à la main est prise telle quelle : le fichier nommé dans config.art.bitmaps
// (<bitmap> → fichier de art/), sinon art/<bitmap>.png. art/<bitmap>_wide.png donne une version
// large séparée (ui/wide/), pour les fonds plein écran (ex. une illustration élargie en 21:9 avec
// Adobe Firefly) ; les versions larges rangées par nom (config.art.wide) sont faites par « art ».
// Usage : cli.mjs <jeu> hd   (après « ui » et « hd-sync » ; sortie : assets de la version HD)
import fs from 'node:fs';
import path from 'node:path';
import sharp from 'sharp';
import { ART, CACHE, HD_ASSETS as OUT, config } from './context.mjs';
import { upscale4Dir } from './esrgan.mjs';
import { minifySvg } from './svg.mjs';

/** Écrans passés en HD (toutes leurs images, y compris états de boutons) ; « all » : tous ceux de config.ui. */
const HD_SCREENS = config.hd?.screens === 'all' ? config.ui?.screens ?? [] : config.hd?.screens ?? [];
/** Éléments masqués dans le jeu (liens externes) : inutile de les agrandir. */
const EXTERNAL = new Set(config.ui?.external ?? []);
/** Images d'interface en AVIF (le plus léger) ; qualité 80 : textes et bords nets des boutons. */
const AVIF = { quality: 80, effort: 4 };

// SVG bruts de ffdec (cache de « pnpm run ui ») : PNG d'origine de chaque bitmap
const UI_CACHE = path.join(CACHE, 'ui');
if (!fs.existsSync(UI_CACHE)) throw new Error('Cache de l\'interface absent : lance d\'abord la commande « ui ».');
/** une image intégrée et le tracé qui l'utilise (avec son numéro de bitmap) */
const EMBED = /(<image [^>]*xlink:href=")data:image\/[a-zA-Z]+;base64,([A-Za-z0-9+/=]+)("[^>]*\/>\s*<\/pattern>\s*<path [^>]*fill-bitmapId="(\d+)")/g;
const originals = new Map();
for (const f of fs.readdirSync(UI_CACHE).filter((n) => n.endsWith('.svg'))) {
  const svg = fs.readFileSync(path.join(UI_CACHE, f), 'utf8');
  for (const m of svg.matchAll(EMBED)) if (!originals.has(m[4])) originals.set(m[4], m[2]);
}

// Images des écrans demandés : images seules et formes mixtes
const ui = JSON.parse(fs.readFileSync(path.join(OUT, 'ui', 'ui.json'), 'utf8'));
const rawSvg = (id) => path.join(UI_CACHE, `${id}.svg`);
const single = new Set(), mixed = new Set(), seen = new Set();
const walk = (id) => {
  if (seen.has(id)) return;
  seen.add(id);
  const sp = ui.sprites[id];
  if (sp) {
    for (const fr of sp.frames) for (const o of fr ?? []) if (!EXTERNAL.has(o.n)) walk(o.c);
  } else if (ui.bitmaps?.[id]) {
    for (const b of ui.bitmaps[id]) single.add(String(b[0]));
  } else if (ui.shapes[id] && fs.existsSync(rawSvg(id)) && fs.readFileSync(rawSvg(id), 'utf8').includes('<image ')) {
    mixed.add(id);
  }
};
for (const s of HD_SCREENS) walk(ui.symbols[s]);

const tmp = path.join(CACHE, 'hd_tmp');
/** Bitmaps déjà agrandis ×4 (Real-ESRGAN), gardés d'une fois sur l'autre. */
const X4_CACHE = path.join(CACHE, 'hd_x4');
fs.mkdirSync(X4_CACHE, { recursive: true });
fs.rmSync(tmp, { recursive: true, force: true });
fs.mkdirSync(tmp, { recursive: true });

/** Image faite à la main d'un bitmap : fichier nommé (config.art.bitmaps), sinon art/<bitmap>.png ; null si absente. */
const NAMED = config.art?.bitmaps ?? {};
function artPng(id) {
  const f = path.join(ART, typeof NAMED[id] === 'string' ? NAMED[id] : `${id}.png`);
  return fs.existsSync(f) ? f : null;
}

// Agrandissement en un seul lot de tous les bitmaps utiles qui ne sont ni dans art/ ni en cache
const needed = new Set(single);
for (const id of mixed) for (const m of fs.readFileSync(rawSvg(id), 'utf8').matchAll(EMBED)) needed.add(m[4]);
const todo = [...needed].filter((id) => originals.has(id) && !artPng(id) && !fs.existsSync(path.join(X4_CACHE, `${id}.png`)));
if (todo.length) {
  console.log(`Real-ESRGAN : ${todo.length} images à agrandir…`);
  const tmpIn = path.join(tmp, 'in'), tmpOut = path.join(tmp, 'out');
  fs.mkdirSync(tmpIn, { recursive: true });
  for (const id of todo) fs.writeFileSync(path.join(tmpIn, `${id}.png`), Buffer.from(originals.get(id), 'base64'));
  await upscale4Dir(tmpIn, tmpOut);
  for (const id of todo) fs.renameSync(path.join(tmpOut, `${id}.png`), path.join(X4_CACHE, `${id}.png`));
}

/** PNG ×4 d'un bitmap : image fournie à la main (art/) si elle existe, sinon version agrandie en cache. */
function hdPng(id) {
  const art = artPng(id);
  if (art) return art;
  const hd = path.join(X4_CACHE, `${id}.png`);
  return fs.existsSync(hd) ? hd : null;
}

let total = 0;
// Versions larges fournies à la main (art/<bitmap>_wide.png, ex. élargies en 21:9 avec Adobe
// Firefly) → ui/wide/<bitmap>.avif, pour les fonds plein écran de la version HD. L'image normale
// reste à son format d'origine (en HD) pour les écrans qui l'affichent dans le cadre 700 × 470.
fs.rmSync(path.join(OUT, 'ui', 'wide'), { recursive: true, force: true });
for (const f of fs.existsSync(ART) ? fs.readdirSync(ART).filter((n) => /^\d+_wide\.png$/.test(n)) : []) {
  fs.mkdirSync(path.join(OUT, 'ui', 'wide'), { recursive: true });
  const id = f.split('_')[0];
  const dst = path.join(OUT, 'ui', 'wide', `${id}.avif`);
  await sharp(path.join(ART, f)).avif(AVIF).toFile(dst);
  total += fs.statSync(dst).size;
  const m = await sharp(dst).metadata();
  console.log(`large ${id} → ${m.width}×${m.height}`);
}
for (const id of single) {
  const hd = hdPng(id);
  if (!hd) { console.warn(`Bitmap ${id} introuvable`); continue; }
  const dst = path.join(OUT, 'ui', 'img', `${id}.avif`);
  await sharp(hd).avif(AVIF).toFile(dst);
  total += fs.statSync(dst).size;
  const m = await sharp(dst).metadata();
  console.log(`image ${id} → ${m.width}×${m.height}`);
}
for (const id of mixed) {
  let svg = fs.readFileSync(rawSvg(id), 'utf8');
  // versions HD (AVIF) des images de la forme, puis remplacement dans le SVG brut
  const avif = new Map();
  for (const m of svg.matchAll(EMBED)) {
    const hd = hdPng(m[4]);
    if (hd && !avif.has(m[4])) avif.set(m[4], (await sharp(hd).avif(AVIF).toBuffer()).toString('base64'));
  }
  svg = svg.replace(EMBED, (all, head, _old, tail, bmp) => (avif.has(bmp) ? `${head}data:image/avif;base64,${avif.get(bmp)}${tail}` : all));
  const w = /width="([\d.]+)px"/.exec(svg)?.[1], h = /height="([\d.]+)px"/.exec(svg)?.[1];
  if (w && h && !svg.includes('viewBox')) svg = svg.replace('<svg ', `<svg viewBox="0 0 ${w} ${h}" `);
  const dst = path.join(OUT, 'ui', 'svg', `${id}.svg`);
  fs.writeFileSync(dst, minifySvg(svg));
  total += fs.statSync(dst).size;
  console.log(`forme ${id} : ${avif.size} image(s) intégrée(s) en HD`);
}
fs.rmSync(tmp, { recursive: true, force: true });
console.log(`HD : ${single.size} images, ${mixed.size} formes · ${(total / 1048576).toFixed(1)} Mo`);
