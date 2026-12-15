// Aperçu des unités extraites d'un jeu : une ligne par unité, quatre colonnes (standby, move, attack,
// dead), chaque unité dessinée à son échelle d'origine (réduite seulement si elle dépasse la case).
//   node flash-toolkit/tools/preview-units.mjs <dossier du jeu> [--hd]
// Lit <jeu>/assets/units/*.json (ou assets-hd/ avec --hd) et écrit <jeu>/apercu-unites.png.
import fs from 'node:fs';
import path from 'node:path';
import sharp from 'sharp';

const args = process.argv.slice(2);
const game = path.resolve(args.find((a) => !a.startsWith('--')) ?? '');
const dir = path.join(game, args.includes('--hd') ? 'assets-hd' : 'assets', 'units');
if (!fs.existsSync(dir)) { console.error(`Dossier introuvable : ${dir}`); process.exit(1); }

// colonnes : [nom affiché, noms d'animation acceptés, moment de l'image choisie dans l'animation]
const CANDIDATES = [
  ['standby', ['standby', 'stand', 'idle'], 0.3],
  ['move', ['move', 'walk'], 0.3],
  ['attack', ['attack', 'attack_1'], 0.45],
  ['hit', ['hit', 'hit_stun'], 0.5],
  ['dead', ['dead'], 0.6],
];
const CAP = 340; // côté maximal d'une case, en px
const STRIDE = 15;

/** Dessine l'image `f` d'une unité : PNG transparent à l'échelle `s` (affine par pièce), ou null. */
async function frame(j, sheets, f, s) {
  const first = j.frameStart[f], count = j.frameCount[f];
  if (first === undefined || !count) return null;
  const parts = [];
  let x0 = 1e9, y0 = 1e9, x1 = -1e9, y1 = -1e9;
  for (let k = first; k < first + count; k++) {
    const p = k * STRIDE, g = (o) => j.inst[p + o];
    const [sh, rx, ry, rw, rh] = j.regions[g(0)];
    const [a, b, c, d, tx, ty] = [1, 2, 3, 4, 5, 6].map(g);
    const m = [[(s * a) / rw, (s * c) / rh], [(s * b) / rw, (s * d) / rh]];
    const cs = [[0, 0], [rw, 0], [0, rh], [rw, rh]].map(([u, v]) => [m[0][0] * u + m[0][1] * v, m[1][0] * u + m[1][1] * v]);
    const minX = Math.min(...cs.map((e) => e[0])), minY = Math.min(...cs.map((e) => e[1]));
    const maxX = Math.max(...cs.map((e) => e[0])), maxY = Math.max(...cs.map((e) => e[1]));
    const left = Math.round(s * tx + minX), top = Math.round(s * ty + minY);
    x0 = Math.min(x0, left); y0 = Math.min(y0, top);
    x1 = Math.max(x1, left + Math.ceil(maxX - minX)); y1 = Math.max(y1, top + Math.ceil(maxY - minY));
    parts.push({ sh, rx, ry, rw, rh, m, left, top });
  }
  const W = Math.max(1, x1 - x0), H = Math.max(1, y1 - y0), layers = [];
  for (const q of parts) {
    try {
      const img = await sharp(sheets[q.sh]).extract({ left: Math.round(q.rx), top: Math.round(q.ry), width: Math.round(q.rw), height: Math.round(q.rh) })
        .ensureAlpha().affine(q.m, { background: { r: 0, g: 0, b: 0, alpha: 0 } }).png().toBuffer();
      const md = await sharp(img).metadata();
      if (q.left - x0 + md.width <= W && q.top - y0 + md.height <= H) layers.push({ input: img, left: q.left - x0, top: q.top - y0 });
    } catch { /* pièce illisible : ignorée */ }
  }
  if (!layers.length) return null;
  const png = await sharp({ create: { width: W, height: H, channels: 4, background: { r: 0, g: 0, b: 0, alpha: 0 } } }).composite(layers).png().toBuffer();
  return { png, w: W, h: H };
}

const ALIASES = ['standby', 'stand', 'idle', 'move', 'walk', 'attack', 'attack_1', 'hit', 'hit_stun', 'dead'];
// les projectiles et effets (shoot, explode…) n'ont aucune de ces animations : ils n'ont pas de ligne
const names = fs.readdirSync(dir).filter((n) => n.endsWith('.json')).map((n) => n.slice(0, -5))
  .filter((n) => ALIASES.some((x) => JSON.parse(fs.readFileSync(path.join(dir, `${n}.json`), 'utf8')).anims?.[x])).sort();
const allAnims = names.map((n) => JSON.parse(fs.readFileSync(path.join(dir, `${n}.json`), 'utf8')).anims ?? {});
const has = (aliases) => allAnims.some((a) => aliases.some((x) => a[x]));
// « hit » seulement quand le jeu n'a pas d'animation de repos (EW2 : l'unité marche en place)
const ANIMS = CANDIDATES.filter(([name, aliases]) => has(aliases) && (name !== 'hit' || !has(CANDIDATES[0][1])));
const cells = []; // [unité][colonne] = { png, w, h } | null
for (const name of names) {
  const j = JSON.parse(fs.readFileSync(path.join(dir, `${name}.json`), 'utf8'));
  const sheets = j.sheets.map((s) => path.join(dir, s.file));
  const row = [];
  for (const [, aliases, at] of ANIMS) {
    const a = aliases.map((x) => j.anims?.[x]).find(Boolean);
    if (!a) { row.push(null); continue; }
    let r = await frame(j, sheets, Math.min(a.start + Math.floor(a.length * at), j.frameStart.length - 1), 1);
    if (r && Math.max(r.w, r.h) > CAP) {
      const k = CAP / Math.max(r.w, r.h), w = Math.round(r.w * k), h = Math.round(r.h * k);
      r = { png: await sharp(r.png).resize(w, h).png().toBuffer(), w, h };
    }
    row.push(r);
  }
  cells.push(row);
  process.stdout.write(`\r${cells.length} / ${names.length} ${name}          `);
}
process.stdout.write('\n');

// mise en page : colonne de noms, puis 4 colonnes de largeur maximale, lignes de hauteur maximale
const PAD = 14, LABEL = 150, HEAD = 34;
const colW = ANIMS.map((_, c) => Math.max(60, ...cells.map((r) => r[c]?.w ?? 0)) + PAD * 2);
const rowH = cells.map((r) => Math.max(60, ...r.map((c) => c?.h ?? 0)) + PAD * 2);
const W = LABEL + colW.reduce((a, b) => a + b, 0), H = HEAD + rowH.reduce((a, b) => a + b, 0);
const esc = (t) => t.replace(/&/g, '&amp;').replace(/</g, '&lt;');
let svg = `<svg xmlns="http://www.w3.org/2000/svg" width="${W}" height="${H}"><rect width="${W}" height="${H}" fill="#2a2119"/>`;
let x = LABEL;
ANIMS.forEach(([anim], c) => { svg += `<text x="${x + 10}" y="22" font-family="sans-serif" font-size="14" fill="#b9a98a">${anim}</text>`; x += colW[c]; });
let y = HEAD;
names.forEach((name, i) => {
  svg += `<line x1="0" y1="${y}" x2="${W}" y2="${y}" stroke="#4a3b2b" stroke-width="1"/>`;
  svg += `<text x="12" y="${y + 24}" font-family="sans-serif" font-size="15" fill="#e8dcc0">${esc(name.replace(/_mc$/, ''))}</text>`;
  y += rowH[i];
});
svg += '</svg>';
const composite = [];
y = HEAD;
cells.forEach((row, i) => {
  let cx = LABEL;
  row.forEach((cell, c) => {
    if (cell) composite.push({ input: cell.png, left: cx + Math.round((colW[c] - cell.w) / 2), top: y + Math.round((rowH[i] - cell.h) / 2) });
    cx += colW[c];
  });
  y += rowH[i];
});
const out = path.join(game, 'apercu-unites.png');
const bg = await sharp(Buffer.from(svg)).png().toBuffer();
await sharp(bg).composite(composite).png({ compressionLevel: 9 }).toFile(out);
console.log(`${names.length} unités → ${out} (${W} × ${H})`);
