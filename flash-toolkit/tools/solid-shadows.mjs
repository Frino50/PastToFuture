/**
/**
 * Ombres au sol des unités d'EW4 : une tache grise ou noire semi-transparente peinte DANS le bitmap
 * de chaque image, aux bords crénelés une fois agrandie par l'IA. Chez EW5 l'ombre est une pièce à
 * part (une ellipse noire lisse, la même pour toutes les unités), posée derrière le personnage.
 * Cette fonction repère l'ombre peinte (plage uniforme, ou tache sombre translucide en bas de
 * l'image, plus large que haute), l'efface du bitmap et renvoie sa boîte (pixels de la région),
 * pour qu'on y pose la pièce d'ombre d'EW5.
 * `regions` : [planche, x, y, w, h] ; `data` : pixels RGBA de la planche (modifiés sur place).
 */
export function eraseShadows(data, W, H, regions, sheet, erase = true, minArea = 120) {
  const found = [];
  for (let ri = 0; ri < regions.length; ri++) {
    const [sh, rx, ry, rw, rh] = regions[ri];
    if (sh !== sheet) continue;
    const x0 = Math.round(rx), y0 = Math.round(ry), w = Math.round(rw), h = Math.round(rh);
    if (w < 24 || h < 12) continue;
    const at = (x, y) => ((y0 + y) * W + (x0 + x)) * 4;
    const lowSat = (p, max) => Math.max(data[p], data[p + 1], data[p + 2]) - Math.min(data[p], data[p + 1], data[p + 2]) <= max;
    const avg = (p) => (data[p] + data[p + 1] + data[p + 2]) / 3;

    // masque 1 : plage uniforme, peu colorée, sombre (ombre grise ou noire d'opacité constante)
    const U = new Uint8Array(w * h);
    for (let y = 1; y < h - 1; y++) for (let x = 1; x < w - 1; x++) {
      const p = at(x, y), a = data[p + 3];
      if (a < 90 || !lowSat(p, 30) || avg(p) > 150) continue;
      let ok = true;
      for (let dy = -1; dy <= 1 && ok; dy++) for (let dx = -1; dx <= 1; dx++) {
        const q = at(x + dx, y + dy);
        if (Math.abs(data[q] - data[p]) > 10 || Math.abs(data[q + 1] - data[p + 1]) > 10 || Math.abs(data[q + 2] - data[p + 2]) > 10 || Math.abs(data[q + 3] - a) > 22) { ok = false; break; }
      }
      if (ok) U[y * w + x] = 1;
    }
    // masque 2 : tache noire translucide dans le bas de l'image (l'ombre sous un cheval, un dégradé…)
    const U2 = new Uint8Array(w * h);
    for (let y = Math.floor(h * 0.7); y < h; y++) for (let x = 0; x < w; x++) {
      const p = at(x, y), a = data[p + 3];
      if (a >= 40 && a <= 254 && data[p] < 45 && data[p + 1] < 45 && data[p + 2] < 45) U2[y * w + x] = 1;
    }

    const boxes = [];
    {
      let all = 0, dark = 0, bx0 = w, by0 = h, bx1 = 0, by1 = 0;
      for (let y = 0; y < h; y++) for (let x = 0; x < w; x++) {
        const p = at(x, y), a = data[p + 3];
        if (a < 30) continue;
        all++;
        if (data[p] < 45 && data[p + 1] < 45 && data[p + 2] < 45 && a <= 254) { dark++; bx0 = Math.min(bx0, x); bx1 = Math.max(bx1, x); by0 = Math.min(by0, y); by1 = Math.max(by1, y); }
      }
      if (all > 200 && dark > all * 0.9 && bx1 - bx0 + 1 >= (by1 - by0 + 1) * 2.2) boxes.push({ x0: bx0, x1: bx1, y0: by0, y1: by1 });
    }
    for (const [mask, whole, minAspect, minFill] of [[U, false, 2.2, 0.4], [U2, false, 1.8, 0.22]]) {
      const seen = new Uint8Array(w * h);
      for (let s = 0; s < w * h; s++) {
        if (!mask[s] || seen[s]) continue;
        const stack = [s]; seen[s] = 1; const px = [];
        let bx0 = w, by0 = h, bx1 = 0, by1 = 0;
        while (stack.length) {
          const i = stack.pop(); px.push(i); const x = i % w, y = (i / w) | 0;
          bx0 = Math.min(bx0, x); bx1 = Math.max(bx1, x); by0 = Math.min(by0, y); by1 = Math.max(by1, y);
          for (let dy = -1; dy <= 1; dy++) for (let dx = -1; dx <= 1; dx++) {
            const xx = x + dx, yy = y + dy; if (xx < 0 || yy < 0 || xx >= w || yy >= h) continue;
            const k = yy * w + xx; if (mask[k] && !seen[k]) { seen[k] = 1; stack.push(k); }
          }
        }
        const bw = bx1 - bx0 + 1, bh = by1 - by0 + 1;
        if (px.length < minArea || bw < bh * minAspect || px.length / (bw * bh) < minFill || by0 < h * 0.55) continue;
        void whole;
        // boîte robuste (sans les quelques pixels qui s'accrochent aux sabots ou aux contours)
        const xs = px.map((i) => i % w).sort((a, b) => a - b), ys = px.map((i) => (i / w) | 0).sort((a, b) => a - b);
        const q = (arr, f) => arr[Math.min(arr.length - 1, Math.floor(arr.length * f))];
        boxes.push({ x0: q(xs, 0.01), x1: q(xs, 0.99), y0: q(ys, 0.03), y1: q(ys, 0.97) });
      }
    }
    // fusion des boîtes qui se recouvrent (les deux masques voient la même ombre)
    const merged = [];
    for (const b of boxes) {
      const o = merged.find((m) => b.x0 < m.x1 && b.x1 > m.x0 && b.y0 < m.y1 && b.y1 > m.y0);
      if (o) { o.x0 = Math.min(o.x0, b.x0); o.x1 = Math.max(o.x1, b.x1); o.y0 = Math.min(o.y0, b.y0); o.y1 = Math.max(o.y1, b.y1); } else merged.push({ ...b });
    }
    for (const b of merged) {
      const m = 3;
      // effacer ce qui ressemble à de l'ombre (sombre ou gris, translucide) dans la boîte élargie ;
      // un contour ou un sabot opaque reste
      // couleur et opacité du cœur de l'ombre : la médiane de la boîte
      const px = [];
      for (let y = b.y0; y <= b.y1; y++) for (let x = b.x0; x <= b.x1; x++) { const p = at(x, y); if (data[p + 3] >= 30 && data[p + 3] <= 254 && lowSat(p, 40) && avg(p) <= 160) px.push(p); }
      const med = (o) => { const v = px.map((p) => data[p + o]).sort((a, c) => a - c); return v.length ? v[v.length >> 1] : 0; };
      const sample = px.length > 60 ? { r: med(0), g: med(1), b: med(2), a: med(3), n: px.length } : null;
      if (erase) for (let y = Math.max(0, b.y0 - m); y <= Math.min(h - 1, b.y1 + m); y++) for (let x = Math.max(0, b.x0 - m); x <= Math.min(w - 1, b.x1 + m); x++) {
        const p = at(x, y), a = data[p + 3];
        if (a === 0 || (a === 255 && avg(p) < 45)) continue;
        if (a <= 254 && lowSat(p, 40) && avg(p) <= 160) data[p + 3] = 0;
      }
      found.push({ sample, region: ri, x0: b.x0, y0: b.y0, x1: b.x1 + 1, y1: b.y1 + 1, w, h });
    }
  }
  return found;
}

/**
 * Pose la pièce d'ombre d'EW5 derrière le personnage, comme le font les unités d'origine : UNE ombre
 * simple, centrée sur l'origine de l'unité, de la largeur de son corps (× 1,3 : les montures y
 * ont leur place), haute d'environ 7 px, la même à toutes les images (sauf quand l'unité est en
 * l'air ou projetée). C'est la première pièce de l'image : elle est dessinée au fond.
 * `j` : JSON de l'unité (modifié) ; la planche de l'ombre (`sheet`, `sw` × `sh` px) est ajoutée.
 */
export function addShadowParts(j, sheet, sw, sh, file) {
  const STRIDE = 15;
  const body = (j.boxBody || []).find(Boolean) || [-20, -60, 20, 0];
  const bodyW = body[2] - body[0];
  const w = Math.min(130, Math.max(38.5, bodyW * 1.3)), h = Math.max(6, Math.min(10, w * 0.09));
  const shadowRegion = j.regions.length;
  j.regions.push([sheet, 0, 0, sw, sh]);
  j.sheets.push({ file, width: sw, height: sh });
  // images sans ombre : l'unité est projetée ou en l'air
  const skip = new Set();
  for (const name of ['fly', 'hit_jatuh']) {
    const a = j.anims[name];
    if (a) for (let f = a.start; f < a.start + a.length; f++) skip.add(f);
  }
  const inst = [], start = [], count = [], oldToNew = new Map();
  let framesWith = 0;
  for (let f = 0; f < j.frameStart.length; f++) {
    const first = j.frameStart[f], n = j.frameCount[f];
    start.push(inst.length / STRIDE);
    let added = 0;
    if (!skip.has(f)) {
      inst.push(shadowRegion, w, 0, 0, h, -w / 2, -h / 2 - 0.4, 1, 1, 1, 1, 0, 0, 0, -1);
      added = 1; framesWith++;
    }
    for (let k = first; k < first + n; k++) {
      oldToNew.set(k, inst.length / STRIDE);
      for (let o = 0; o < STRIDE; o++) inst.push(j.inst[k * STRIDE + o]);
    }
    count.push(n + added);
  }
  // `next` : l'indice de la pièce de l'image suivante (-1 : aucune)
  for (const newIdx of oldToNew.values()) {
    const p = newIdx * STRIDE + 14, nx = inst[p];
    if (nx >= 0) inst[p] = oldToNew.get(nx) ?? -1;
  }
  j.inst = inst; j.frameStart = start; j.frameCount = count;
  return { framesWith, framesTotal: j.frameStart.length, w, h };
}

/** Signature de l'ombre d'une unité : la couleur et l'opacité médianes de ses ombres repérées (eraseShadows, sans effacer). */
export function shadowSignature(found) {
  const v = found.map((f) => f.sample).filter(Boolean);
  if (v.length < 1) return null;
  const med = (k) => { const a = v.map((x) => x[k]).sort((p, q) => p - q); return a[a.length >> 1]; };
  return { r: med('r'), g: med('g'), b: med('b'), a: med('a') };
}

/**
 * Efface l'ombre peinte de chaque image d'après sa signature (couleur et opacité) : toutes les taches
 * de cette couleur, translucides, dans le bas de l'image, plus larges que hautes. Les pixels
 * opaques (sabots, contours, jambes) ne sont jamais touchés.
 * Renvoie le nombre de taches effacées.
 */
export function eraseBySignature(data, W, H, regions, sheet, sig, minArea = 80) {
  let count = 0;
  // une ombre devenue presque opaque (agrandie par l'IA) : tout est permis sauf le plein opaque des contours,
  // sauf si sa teinte est grise et uniforme, auquel cas la forme (plate et large) tranche
  const nearOpaque = sig.a >= 235;
  const tol = 16, aMax = nearOpaque ? 255 : Math.min(250, sig.a + 16);
  for (const [sh, rx, ry, rw, rh] of regions) {
    if (sh !== sheet) continue;
    const x0 = Math.round(rx), y0 = Math.round(ry), w = Math.round(rw), h = Math.round(rh);
    if (w < 16 || h < 8) continue;
    const at = (x, y) => ((y0 + y) * W + (x0 + x)) * 4;
    const match = (p, t, aHi) => Math.abs(data[p] - sig.r) <= t && Math.abs(data[p + 1] - sig.g) <= t && Math.abs(data[p + 2] - sig.b) <= t && data[p + 3] >= 12 && data[p + 3] <= aHi;
    const M = new Uint8Array(w * h);
    for (let y = Math.floor(h * 0.4); y < h; y++) for (let x = 0; x < w; x++) if (match(at(x, y), tol, aMax)) M[y * w + x] = 1;
    const seen = new Uint8Array(w * h);
    for (let s = 0; s < w * h; s++) {
      if (!M[s] || seen[s]) continue;
      const stack = [s]; seen[s] = 1; const px = [];
      let bx0 = w, by0 = h, bx1 = 0, by1 = 0;
      while (stack.length) {
        const i = stack.pop(); px.push(i); const x = i % w, y = (i / w) | 0;
        bx0 = Math.min(bx0, x); bx1 = Math.max(bx1, x); by0 = Math.min(by0, y); by1 = Math.max(by1, y);
        for (let dy = -1; dy <= 1; dy++) for (let dx = -1; dx <= 1; dx++) {
          const xx = x + dx, yy = y + dy; if (xx < 0 || yy < 0 || xx >= w || yy >= h) continue;
          const k = yy * w + xx; if (M[k] && !seen[k]) { seen[k] = 1; stack.push(k); }
        }
      }
      const bw = bx1 - bx0 + 1, bh = by1 - by0 + 1;
      if (px.length < minArea || bw < bh * (nearOpaque ? 2.4 : 1.5) || px.length / (bw * bh) < 0.4) continue;
      for (const i of px) data[at(i % w, (i / w) | 0) + 3] = 0;
      // bord adouci : les pixels de la même teinte, plus transparents, qui touchent la tache
      for (const i of px) {
        const x = i % w, y = (i / w) | 0;
        for (let dy = -2; dy <= 2; dy++) for (let dx = -2; dx <= 2; dx++) {
          const xx = x + dx, yy = y + dy; if (xx < 0 || yy < 0 || xx >= w || yy >= h) continue;
          const p = at(xx, yy);
          if (data[p + 3] > 0 && data[p + 3] < aMax && match(p, 40, aMax)) data[p + 3] = 0;
        }
      }
      count++;
    }
  }
  return count;
}

/** Pour chaque image, le nom de son animation (standby, move…), ou null. */
function frameAnims(j) {
  const names = new Array(j.frameStart.length).fill(null);
  for (const [name, r] of Object.entries(j.anims)) {
    if (name === 'all') continue;
    for (let f = r.start; f < r.start + r.length && f < names.length; f++) names[f] = name;
  }
  return names;
}

/**
 * Où est l'ombre peinte, en coordonnées de l'unité : la médiane des boîtes repérées (eraseShadows),
 * ramenées dans le repère du jeu par la matrice de chaque pièce qui les porte, pour toute l'unité
 * (`global`) et pour chaque animation (`byAnim`, quand au moins 3 mesures : l'ombre est plus large
 * en course, en attaque…). Elle est au même endroit par rapport aux pieds sur toutes les images
 * d'une animation : on la retrouve même là où la détection forme par forme échoue.
 */
export function shadowWorldRect(j, found) {
  const STRIDE = 15, names = frameAnims(j);
  const frameOf = new Int32Array(j.inst.length / STRIDE).fill(-1);
  for (let f = 0; f < j.frameStart.length; f++) for (let k = j.frameStart[f]; k < j.frameStart[f] + j.frameCount[f]; k++) frameOf[k] = f;
  const all = { x0: [], x1: [], y0: [], y1: [] }, per = {};
  const byRegion = new Map(found.map((f) => [f.region, f]));
  for (let k = 0; k < j.inst.length / STRIDE; k++) {
    const p = k * STRIDE, f = byRegion.get(j.inst[p]);
    if (!f) continue;
    const [, , , rw, rh] = j.regions[f.region];
    const [a, b, c, d, tx, ty] = [1, 2, 3, 4, 5, 6].map((o) => j.inst[p + o]);
    if (Math.abs(b) > 1e-6 || Math.abs(c) > 1e-6) continue;
    const x0 = tx + (a * f.x0) / rw, x1 = tx + (a * f.x1) / rw, y0 = ty + (d * f.y0) / rh, y1 = ty + (d * f.y1) / rh;
    const an = names[frameOf[k]];
    for (const bag of [all, an ? (per[an] ??= { x0: [], x1: [], y0: [], y1: [] }) : null]) {
      if (!bag) continue;
      bag.x0.push(Math.min(x0, x1)); bag.x1.push(Math.max(x0, x1)); bag.y0.push(Math.min(y0, y1)); bag.y1.push(Math.max(y0, y1));
    }
  }
  if (!all.x0.length) return null;
  const med = (v) => v.slice().sort((p, q) => p - q)[v.length >> 1];
  const rect = (b) => ({ x0: med(b.x0), x1: med(b.x1), y0: med(b.y0), y1: med(b.y1) });
  const byAnim = {};
  for (const [name, b] of Object.entries(per)) if (b.x0.length >= 3) byAnim[name] = rect(b);
  return { global: rect(all), byAnim };
}

/**
 * Efface l'ombre peinte dans la zone de chaque animation (voir shadowWorldRect), sur chaque pièce de
 * la planche `sheet`. Une ombre translucide : les pixels sombres ou gris, peu colorés, qui ne sont
 * pas opaques (un sabot ou un contour opaque reste). Une ombre quasi opaque (grise, `sig.a` ≥ 235) :
 * les pixels de sa couleur exacte, opaques ou non (sur les planches d'origine, d'une teinte unie).
 * Renvoie le nombre de pixels effacés.
 */
export function eraseInWorldRect(data, W, H, j, sheet, rects, sig) {
  const STRIDE = 15, names = frameAnims(j);
  const frameOf = new Int32Array(j.inst.length / STRIDE).fill(-1);
  for (let f = 0; f < j.frameStart.length; f++) for (let k = j.frameStart[f]; k < j.frameStart[f] + j.frameCount[f]; k++) frameOf[k] = f;
  const near = sig.a >= 235, avgMax = Math.max(90, (sig.r + sig.g + sig.b) / 3 + 60);
  let erased = 0;
  for (let k = 0; k < j.inst.length / STRIDE; k++) {
    const p = k * STRIDE;
    const [sh, rx, ry, rw, rh] = j.regions[j.inst[p]];
    if (sh !== sheet) continue;
    const [a, b, c, d, tx, ty] = [1, 2, 3, 4, 5, 6].map((o) => j.inst[p + o]);
    if (Math.abs(b) > 1e-6 || Math.abs(c) > 1e-6 || Math.abs(a) < 1e-6 || Math.abs(d) < 1e-6) continue;
    const rect = rects.byAnim[names[frameOf[k]]] ?? rects.global;
    const cx = (rect.x0 + rect.x1) / 2, cy = (rect.y0 + rect.y1) / 2;
    const hw = ((rect.x1 - rect.x0) / 2) * 1.25 + 2, hh = ((rect.y1 - rect.y0) / 2) * 1.4 + 1.5;
    const x0 = Math.round(rx), y0 = Math.round(ry), w = Math.round(rw), h = Math.round(rh);
    for (let y = 0; y < h; y++) {
      const wy = ty + (d * (y + 0.5)) / rh;
      if (Math.abs(wy - cy) > hh) continue;
      for (let x = 0; x < w; x++) {
        const wx = tx + (a * (x + 0.5)) / rw;
        if (Math.hypot((wx - cx) / hw, (wy - cy) / hh) > 1) continue;
        const q = ((y0 + y) * W + (x0 + x)) * 4, al = data[q + 3];
        if (al === 0) continue;
        const r = data[q], g = data[q + 1], bl = data[q + 2];
        if (near) {
          const tl = sig.tol ?? 14;
          if (Math.abs(r - sig.r) > tl || Math.abs(g - sig.g) > tl || Math.abs(bl - sig.b) > tl) continue;
        } else {
          if (al >= 250 || Math.max(r, g, bl) - Math.min(r, g, bl) > 50 || (r + g + bl) / 3 > avgMax) continue;
        }
        data[q + 3] = 0; erased++;
      }
    }
  }
  return erased;
}

/**
 * Restes minuscules de l'ombre peinte (points, bouts d'ellipse) dans le bas des images : des taches
 * de pixels sombres et translucides de moins de `maxArea` pixels, détachées du reste. Les franges
 * d'antialiasing d'un contour forment de longues chaînes, bien plus grandes : elles restent.
 */
export function eraseSpecks(data, W, H, regions, sheet, maxArea, sig) {
  let count = 0;
  const avgMax = Math.max(90, (sig.r + sig.g + sig.b) / 3 + 60);
  for (const [sh, rx, ry, rw, rh] of regions) {
    if (sh !== sheet) continue;
    const x0 = Math.round(rx), y0 = Math.round(ry), w = Math.round(rw), h = Math.round(rh);
    const at = (x, y) => ((y0 + y) * W + (x0 + x)) * 4;
    const M = new Uint8Array(w * h);
    for (let y = Math.floor(h * 0.55); y < h; y++) for (let x = 0; x < w; x++) {
      const p = at(x, y), a = data[p + 3];
      if (a < 6 || a > 250) continue;
      const r = data[p], g = data[p + 1], b = data[p + 2];
      if (Math.max(r, g, b) - Math.min(r, g, b) <= 50 && (r + g + b) / 3 <= avgMax) M[y * w + x] = 1;
    }
    const seen = new Uint8Array(w * h);
    for (let s = 0; s < w * h; s++) {
      if (!M[s] || seen[s]) continue;
      const stack = [s]; seen[s] = 1; const px = [];
      while (stack.length) {
        const i = stack.pop(); px.push(i); const x = i % w, y = (i / w) | 0;
        for (let dy = -1; dy <= 1; dy++) for (let dx = -1; dx <= 1; dx++) {
          const xx = x + dx, yy = y + dy; if (xx < 0 || yy < 0 || xx >= w || yy >= h) continue;
          const k = yy * w + xx; if (M[k] && !seen[k]) { seen[k] = 1; stack.push(k); }
        }
      }
      if (px.length > maxArea) continue;
      // un reste isolé : aucun pixel opaque ou coloré à moins de 2 pixels
      let touches = false;
      for (const i of px) {
        const x = i % w, y = (i / w) | 0;
        for (let dy = -2; dy <= 2 && !touches; dy++) for (let dx = -2; dx <= 2; dx++) {
          const xx = x + dx, yy = y + dy; if (xx < 0 || yy < 0 || xx >= w || yy >= h || M[yy * w + xx]) continue;
          if (data[at(xx, yy) + 3] > 100) { touches = true; break; }
        }
        if (touches) break;
      }
      if (touches) continue;
      for (const i of px) data[at(i % w, (i / w) | 0) + 3] = 0;
      count++;
    }
  }
  return count;
}

/**
 * Efface le pourtour d'une pixel de chaque pièce quand il est presque transparent : l'agrandissement
 * de la planche entière par l'IA fait déborder une ligne fine et sombre (alpha ~ 15 à 60) sur le
 * bord des pièces (la dernière rangée surtout). Un pixel de contour opaque du personnage reste.
 */
export function clearRegionRims(data, W, H, regions, sheet) {
  let n = 0;
  for (const [sh, rx, ry, rw, rh] of regions) {
    if (sh !== sheet) continue;
    const x0 = Math.round(rx), y0 = Math.round(ry), w = Math.round(rw), h = Math.round(rh);
    const clear = (x, y) => {
      const p = ((y0 + y) * W + (x0 + x)) * 4;
      if (data[p + 3] > 0 && data[p + 3] < 110) { data[p + 3] = 0; n++; }
    };
    for (let x = 0; x < w; x++) { clear(x, 0); clear(x, h - 1); }
    for (let y = 0; y < h; y++) { clear(0, y); clear(w - 1, y); }
  }
  return n;
}
