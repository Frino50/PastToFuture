// Animations d'interface pré-calculées en HD (config.hd.anims), pour les écrans de la version HD.
// Un clip Flash vectoriel (formes, matrices, masques) est rendu image par image à l'échelle
// voulue, puis rangé dans une planche WebP (images identiques partagées) avec sa description
// JSON. Le jeu l'anime ensuite en CSS ou en JS, sans rejouer la timeline Flash.
// Usage : cli.mjs <jeu> anim   (après « ui » et « hd-sync » ; sortie : assets HD, ui/anim/)
import fs from 'node:fs';
import path from 'node:path';
import sharp from 'sharp';
import { HD_ASSETS as OUT, config } from './context.mjs';

/** Animations à produire : nom de sortie, sprite source (id ou nom exporté), échelle. */
const ANIMS = config.hd?.anims ?? [];
/** Images d'interface en AVIF (le plus léger) ; qualité 80 : textes et bords nets des boutons. */
const AVIF = { quality: 80, effort: 4 };

const ui = JSON.parse(fs.readFileSync(path.join(OUT, 'ui', 'ui.json'), 'utf8'));
const shapeSvg = (id) => fs.readFileSync(path.join(OUT, 'ui', 'svg', `${id}.svg`), 'utf8');

/** Contenu d'une forme dans son propre repère, identifiants préfixés (dégradés uniques). */
function shapeBody(id, prefix) {
  const [x, y] = ui.shapes[id];
  const body = shapeSvg(id).replace(/^<svg[^>]*>/, '').replace(/<\/svg>\s*$/, '')
    .replace(/id="([^"]+)"/g, `id="${prefix}$1"`)
    .replace(/url\(#([^)]+)\)/g, `url(#${prefix}$1)`)
    .replace(/href="#([^"]+)"/g, `href="#${prefix}$1"`);
  return `<g transform="translate(${x} ${y})">${body}</g>`;
}

/** Silhouette blanche opaque d'une forme : masque Flash (couleur et transparence ignorées). */
const silhouette = (id, prefix) => shapeBody(id, prefix)
  .replace(/fill="[^"]*"/g, 'fill="#fff"').replace(/stroke="(?!none)[^"]*"/g, 'stroke="#fff"')
  .replace(/(fill-opacity|stroke-opacity|opacity)="[^"]*"/g, '');

const mat = (m) => (m ? `matrix(${m.join(' ')})` : '');

/** SVG d'une image de la timeline (liste d'affichage complète, triée par profondeur). */
function frameSvg(list, box, scale) {
  let n = 0, defs = '', body = '', maskEnd = 0;
  for (const o of [...list].sort((a, b) => a.d - b.d)) {
    if (!ui.shapes[o.c]) throw new Error(`Élément ${o.c} non géré (seules les formes le sont)`);
    if (o.cx) throw new Error(`Transformation de couleur non gérée (élément ${o.c})`);
    const p = `s${n++}_`;
    if (o.mask) {
      if (maskEnd) body += '</g>';
      defs += `<mask id="${p}m" maskUnits="userSpaceOnUse" x="${box[0]}" y="${box[1]}" width="${box[2]}" height="${box[3]}"><g transform="${mat(o.m)}">${silhouette(o.c, p)}</g></mask>`;
      body += `<g mask="url(#${p}m)">`;
      maskEnd = o.mask;
      continue;
    }
    if (maskEnd && o.d > maskEnd) { body += '</g>'; maskEnd = 0; }
    body += `<g transform="${mat(o.m)}">${shapeBody(o.c, p)}</g>`;
  }
  if (maskEnd) body += '</g>';
  const [x, y, w, h] = box;
  return `<svg xmlns="http://www.w3.org/2000/svg" xmlns:xlink="http://www.w3.org/1999/xlink" viewBox="${x} ${y} ${w} ${h}" width="${Math.round(w * scale)}" height="${Math.round(h * scale)}"><defs>${defs}</defs>${body}</svg>`;
}

fs.mkdirSync(path.join(OUT, 'ui', 'anim'), { recursive: true });
for (const a of ANIMS) {
  const id = typeof a.sprite === 'number' ? a.sprite : ui.symbols[a.sprite];
  const sp = ui.sprites[id];
  if (!sp) throw new Error(`Sprite ${a.sprite} introuvable`);
  // cadre : celui du masque principal s'il y en a un, sinon l'union des formes
  const all = sp.frames.flatMap((f) => f ?? []);
  const masks = all.filter((o) => o.mask);
  const boxes = (masks.length ? masks : all).map((o) => {
    const [bx, by, bw, bh] = ui.shapes[o.c];
    const m = o.m ?? [1, 0, 0, 1, 0, 0];
    return [m[0] * bx + m[4], m[3] * by + m[5], m[0] * (bx + bw) + m[4], m[3] * (by + bh) + m[5]];
  });
  const x0 = Math.floor(Math.min(...boxes.map((b) => b[0]))), y0 = Math.floor(Math.min(...boxes.map((b) => b[1])));
  const box = [x0, y0, Math.ceil(Math.max(...boxes.map((b) => b[2]))) - x0, Math.ceil(Math.max(...boxes.map((b) => b[3]))) - y0];

  // images distinctes (une image « null » reprend la précédente)
  const unique = [], index = new Map(), sequence = [];
  let list = [];
  for (const f of sp.frames) {
    if (f) list = f;
    const svg = frameSvg(list, box, a.scale);
    if (!index.has(svg)) { index.set(svg, unique.length); unique.push(svg); }
    sequence.push(index.get(svg));
  }
  const fw = Math.round(box[2] * a.scale), fh = Math.round(box[3] * a.scale);
  const cols = Math.max(1, Math.min(unique.length, Math.floor(4096 / fw)));
  const rows = Math.ceil(unique.length / cols);
  const tiles = await Promise.all(unique.map(async (svg, k) => ({
    input: await sharp(Buffer.from(svg)).png().toBuffer(), left: (k % cols) * fw, top: Math.floor(k / cols) * fh,
  })));
  const dst = path.join(OUT, 'ui', 'anim', `${a.name}.avif`);
  await sharp({ create: { width: cols * fw, height: rows * fh, channels: 4, background: { r: 0, g: 0, b: 0, alpha: 0 } } })
    .composite(tiles).avif(AVIF).toFile(dst);
  // box : position et taille du cadre dans le repère du sprite (unités Flash)
  fs.writeFileSync(path.join(OUT, 'ui', 'anim', `${a.name}.json`), JSON.stringify({ fps: 22, box, cols, frames: unique.length, sequence }));
  console.log(`${a.name} : ${sp.frames.length} images (${unique.length} distinctes), ${cols * fw}×${rows * fh}, ${(fs.statSync(dst).size / 1024).toFixed(0)} Ko`);
}
