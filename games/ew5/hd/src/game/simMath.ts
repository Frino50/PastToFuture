// Fonctions mathématiques de la simulation de bataille, identiques au bit près en TypeScript
// et en Rust (sim/src/simmath.rs) : Math.sin, Math.cos, Math.atan2 et Math.pow dépendent du
// moteur JavaScript (V8 et Rust ne donnent pas toujours le même dernier bit), et un bit de
// différence sur la trajectoire d'une flèche suffit à faire diverger deux batailles.
// Algorithmes de fdlibm (repris par musl) : uniquement des + − × ÷ et des lectures de bits,
// exacts en IEEE 754 dans les deux langages.

const buf = new DataView(new ArrayBuffer(8));
/** 32 bits de poids fort de x (signe, exposant, début de la mantisse). */
function high(x: number): number {
  buf.setFloat64(0, x);
  return buf.getInt32(0);
}
/** 32 bits de poids faible de x. */
function low(x: number): number {
  buf.setFloat64(0, x);
  return buf.getUint32(4);
}
/** Exposant brut (11 bits) de x. */
const exponent = (x: number) => (high(x) >>> 20) & 0x7ff;

// --- sin, cos -----------------------------------------------------------------------------

const S1 = -1.66666666666666324348e-01, S2 = 8.33333333332248946124e-03, S3 = -1.98412698298579493134e-04;
const S4 = 2.75573137070700676789e-06, S5 = -2.50507602534068634195e-08, S6 = 1.58969099521155010221e-10;
const C1 = 4.16666666666666019037e-02, C2 = -1.38888888888741095749e-03, C3 = 2.48015872894767294178e-05;
const C4 = -2.75573143513906633035e-07, C5 = 2.08757232129817482790e-09, C6 = -1.13596475577881948265e-11;

/** sin sur [-π/4, π/4], x + y étant l'argument réduit (y : sa partie basse). */
function kernelSin(x: number, y: number, iy: boolean): number {
  const z = x * x, w = z * z;
  const r = S2 + z * (S3 + z * S4) + z * w * (S5 + z * S6);
  const v = z * x;
  return iy ? x - ((z * (0.5 * y - v * r) - y) - v * S1) : x + v * (S1 + z * r);
}
/** cos sur [-π/4, π/4]. */
function kernelCos(x: number, y: number): number {
  const z = x * x, w = z * z;
  const r = z * (C1 + z * (C2 + z * C3)) + w * w * (C4 + z * (C5 + z * C6));
  const hz = 0.5 * z, v = 1.0 - hz;
  return v + (((1.0 - v) - hz) + (z * r - x * y));
}

const TOINT = 1.5 / 2.220446049250313e-16, PIO4 = 0.7853981633974483, INVPIO2 = 6.36619772367581382433e-01;
const PIO2_1 = 1.57079632673412561417e+00, PIO2_1T = 6.07710050650619224932e-11;
const PIO2_2 = 6.07710050630396597660e-11, PIO2_2T = 2.02226624879595063154e-21;
const PIO2_3 = 2.02226624871116645580e-21, PIO2_3T = 8.47842766036889956997e-32;
const reduced = [0, 0];

/**
 * Réduit x à x − n·π/2 dans [-π/4, π/4] (parties haute et basse dans `reduced`), renvoie n.
 * Méthode « moyenne » de fdlibm, exacte pour |x| < 2^20 · π/2 (largement assez : la simulation
 * ne prend le sinus que d'angles).
 */
function remPio2(x: number): number {
  let fn = x * INVPIO2 + TOINT - TOINT;
  let n = fn | 0;
  let r = x - fn * PIO2_1, w = fn * PIO2_1T;
  if (r - w < -PIO4) { n--; fn--; r = x - fn * PIO2_1; w = fn * PIO2_1T; }
  else if (r - w > PIO4) { n++; fn++; r = x - fn * PIO2_1; w = fn * PIO2_1T; }
  let y0 = r - w;
  const ex = exponent(x);
  if (ex - exponent(y0) > 16) {
    let t = r;
    w = fn * PIO2_2; r = t - w; w = fn * PIO2_2T - ((t - r) - w); y0 = r - w;
    if (ex - exponent(y0) > 49) {
      t = r;
      w = fn * PIO2_3; r = t - w; w = fn * PIO2_3T - ((t - r) - w); y0 = r - w;
    }
  }
  reduced[0] = y0;
  reduced[1] = (r - y0) - w;
  return n;
}

export function sin(x: number): number {
  const ix = high(x) & 0x7fffffff;
  if (ix <= 0x3fe921fb) return ix < 0x3e500000 ? x : kernelSin(x, 0, false); // |x| ≤ π/4
  if (ix >= 0x7ff00000) return NaN;
  const n = remPio2(x), [a, b] = reduced;
  switch (n & 3) {
    case 0: return kernelSin(a, b, true);
    case 1: return kernelCos(a, b);
    case 2: return -kernelSin(a, b, true);
    default: return -kernelCos(a, b);
  }
}

export function cos(x: number): number {
  const ix = high(x) & 0x7fffffff;
  if (ix <= 0x3fe921fb) return ix < 0x3e46a09e ? 1.0 : kernelCos(x, 0); // |x| ≤ π/4
  if (ix >= 0x7ff00000) return NaN;
  const n = remPio2(x), [a, b] = reduced;
  switch (n & 3) {
    case 0: return kernelCos(a, b);
    case 1: return -kernelSin(a, b, true);
    case 2: return -kernelCos(a, b);
    default: return kernelSin(a, b, true);
  }
}

// --- atan, atan2 --------------------------------------------------------------------------

const ATANHI = [4.63647609000806093515e-01, 7.85398163397448278999e-01, 9.82793723247329054082e-01, 1.57079632679489655800e+00];
const ATANLO = [2.26987774529616870924e-17, 3.06161699786838301793e-17, 1.39033110312309984516e-17, 6.12323399573676603587e-17];
const AT = [
  3.33333333333329318027e-01, -1.99999999998764832476e-01, 1.42857142725034663711e-01, -1.11111104054623557880e-01,
  9.09088713343650656196e-02, -7.69187620504482999495e-02, 6.66107313738753120669e-02, -5.83357013379057348645e-02,
  4.97687799461593236017e-02, -3.65315727442169155270e-02, 1.62858201153657823623e-02,
];

export function atan(x: number): number {
  const hx = high(x), ix = hx & 0x7fffffff, negative = hx < 0;
  if (ix >= 0x44100000) { // |x| ≥ 2^66
    if (x !== x) return x;
    return negative ? -ATANHI[3] : ATANHI[3];
  }
  let id: number;
  if (ix < 0x3fdc0000) { // |x| < 0.4375
    if (ix < 0x3e400000) return x; // |x| < 2^-27
    id = -1;
  } else {
    x = Math.abs(x);
    if (ix < 0x3ff30000) { // |x| < 1.1875
      if (ix < 0x3fe60000) { id = 0; x = (2.0 * x - 1.0) / (2.0 + x); } // 7/16 ≤ |x| < 11/16
      else { id = 1; x = (x - 1.0) / (x + 1.0); } // 11/16 ≤ |x| < 19/16
    } else if (ix < 0x40038000) { id = 2; x = (x - 1.5) / (1.0 + 1.5 * x); } // |x| < 2.4375
    else { id = 3; x = -1.0 / x; }
  }
  const z = x * x, w = z * z;
  const s1 = z * (AT[0] + w * (AT[2] + w * (AT[4] + w * (AT[6] + w * (AT[8] + w * AT[10])))));
  const s2 = w * (AT[1] + w * (AT[3] + w * (AT[5] + w * (AT[7] + w * AT[9]))));
  if (id < 0) return x - x * (s1 + s2);
  const r = ATANHI[id] - ((x * (s1 + s2) - ATANLO[id]) - x);
  return negative ? -r : r;
}

const PI = 3.1415926535897931160e+00, PI_LO = 1.2246467991473531772e-16;

export function atan2(y: number, x: number): number {
  if (x !== x || y !== y) return x + y;
  const hx = high(x), lx = low(x), hy = high(y), ly = low(y);
  if (hx === 0x3ff00000 && lx === 0) return atan(y); // x = 1
  const m = (hy < 0 ? 1 : 0) | (hx < 0 ? 2 : 0); // 2 × signe(x) + signe(y)
  const ix = hx & 0x7fffffff, iy = hy & 0x7fffffff;
  if ((iy | ly) === 0) return m < 2 ? y : m === 2 ? PI : -PI; // y = 0
  if ((ix | lx) === 0) return m & 1 ? -PI / 2 : PI / 2; // x = 0
  if (ix === 0x7ff00000) { // x infini
    if (iy === 0x7ff00000) return [PI / 4, -PI / 4, 3 * PI / 4, -3 * PI / 4][m];
    return [0, -0, PI, -PI][m];
  }
  if (ix + (64 << 20) < iy || iy === 0x7ff00000) return m & 1 ? -PI / 2 : PI / 2; // |y/x| > 2^64
  const z = (m & 2) && iy + (64 << 20) < ix ? 0 : atan(Math.abs(y / x)); // |y/x| < 2^-64, x < 0
  switch (m) {
    case 0: return z;
    case 1: return -z;
    case 2: return PI - (z - PI_LO);
    default: return (z - PI_LO) - PI;
  }
}

// --- Constantes ---------------------------------------------------------------------------

/**
 * Math.pow(0.98, 22 / 30) et Math.pow(0.3, 22 / 30) : frottements par pas de simulation
 * (0,98 et 0,3 par image Flash, 22/30 image par pas), écrits en dur pour être les mêmes en Rust.
 */
export const DRAG_98 = 0.9852938881579233;
export const DRAG_30 = 0.41357624595861614;
