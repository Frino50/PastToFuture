// Images faites à la main rangées par nom (config.art), pour la version HD : au lieu d'un numéro
// de bitmap à la racine de art/, un vrai nom dans un dossier (ex. des portraits retravaillés
// avec Adobe Firefly).
//   - config.art.folders : pour chaque dossier, tous ses <nom>.png (sous-dossiers compris)
//     → ui/<dossier>/<nom>.avif. Les sous-dossiers ne servent qu'à ranger : le nom doit être
//     unique dans le dossier.
//   - config.art.wide : <bitmap> → fichier de art/, version large d'un fond plein écran
//     (ui/wide/<bitmap>.avif), par exemple une illustration élargie en 21:9.
//   - config.art.bitmaps : <bitmap> → image de art/ qui remplace celle du jeu
//     (ui/img/<bitmap>.avif), partout où elle est affichée : un fichier pris tel quel, ou
//     { from, crop: [x, y, côté], size } pour un carré découpé dans une image plus grande
//     (x, y et côté en fractions de sa largeur ; size : côté en pixels de l'image produite).
//     Ex. le médaillon d'une unité, découpé dans son grand portrait.
//     Un fichier pris tel quel est aussi lu par « hd », qui l'intègre aux formes SVG.
// Usage : cli.mjs <jeu> art   (après « hd », qui régénère ui/img/ et vide ui/wide/)
import fs from 'node:fs';
import path from 'node:path';
import sharp from 'sharp';
import { ART, HD_ASSETS as OUT, config } from './context.mjs';

/** Même réglage que les autres images d'interface (upscale-hd.mjs). */
const AVIF = { quality: 80, effort: 4 };

/** Tous les PNG d'un dossier, sous-dossiers compris. */
function pngs(dir) {
  const out = [];
  for (const e of fs.readdirSync(dir, { withFileTypes: true })) {
    const f = path.join(dir, e.name);
    if (e.isDirectory()) out.push(...pngs(f));
    else if (/\.png$/i.test(e.name)) out.push(f);
  }
  return out.sort();
}

let count = 0, total = 0;
async function convert(src, dst, cut) {
  fs.mkdirSync(path.dirname(dst), { recursive: true });
  let img = sharp(src);
  if (cut) {
    const { width, height } = await img.metadata();
    const [x, y, side] = cut.crop.map((v) => Math.round(v * width));
    if (x < 0 || y < 0 || side <= 0 || x + side > width || y + side > height) throw new Error(`Découpe hors de l'image : ${src} (${width}×${height}, crop ${cut.crop})`);
    img = img.extract({ left: x, top: y, width: side, height: side });
    if (cut.size) img = img.resize(cut.size, cut.size, { kernel: 'lanczos3' });
  }
  await img.avif(AVIF).toFile(dst);
  const m = await sharp(dst).metadata();
  count++;
  total += fs.statSync(dst).size;
  console.log(`${path.relative(ART, src).replaceAll('\\', '/')} → ${path.relative(OUT, dst).replaceAll('\\', '/')} (${m.width}×${m.height})`);
}

for (const folder of config.art?.folders ?? []) {
  const src = path.join(ART, folder), dst = path.join(OUT, 'ui', folder);
  // tout est régénéré : une image retirée de art/ disparaît aussi du jeu
  fs.rmSync(dst, { recursive: true, force: true });
  if (!fs.existsSync(src)) { console.warn(`Dossier absent : art/${folder}`); continue; }
  const seen = new Map();
  for (const f of pngs(src)) {
    const name = path.basename(f).replace(/\.png$/i, '');
    if (seen.has(name)) throw new Error(`Deux images portent le nom « ${name} » dans art/${folder} : ${seen.get(name)} et ${f}`);
    seen.set(name, f);
    await convert(f, path.join(dst, `${name}.avif`));
  }
}

for (const [bitmap, file] of Object.entries(config.art?.wide ?? {})) {
  const src = path.join(ART, file);
  if (!fs.existsSync(src)) { console.warn(`Image absente : art/${file} (fond ${bitmap})`); continue; }
  await convert(src, path.join(OUT, 'ui', 'wide', `${bitmap}.avif`));
}

for (const [bitmap, entry] of Object.entries(config.art?.bitmaps ?? {})) {
  const cut = typeof entry === 'string' ? null : entry;
  const file = cut ? cut.from : entry;
  const src = path.join(ART, file);
  if (!fs.existsSync(src)) { console.warn(`Image absente : art/${file} (bitmap ${bitmap})`); continue; }
  await convert(src, path.join(OUT, 'ui', 'img', `${bitmap}.avif`), cut);
}
console.log(`Images nommées : ${count} · ${(total / 1048576).toFixed(1)} Mo`);
