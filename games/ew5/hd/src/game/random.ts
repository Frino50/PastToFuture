// Hasard de la simulation de bataille, à graine : même graine et mêmes ordres → même bataille,
// image par image (replays, multijoueur, comparaison avec la future version Rust).
// Générateur mulberry32 : uniquement des opérations sur des entiers de 32 bits, que Rust
// reproduit à l'identique (u32 avec wrapping_add / wrapping_mul).
// Toute la simulation (world.ts, effects.ts, stage.ts) tire ses nombres de `random` ; le rendu,
// l'interface et le son n'y touchent pas (ils gardent Math.random si besoin).

export class Random {
  /** état interne (u32) : le lire et le remettre permet de reprendre une suite */
  state: number;

  constructor(seed = 1) {
    this.state = seed >>> 0;
  }

  /** Recommence la suite depuis cette graine. */
  seed(seed: number) {
    this.state = seed >>> 0;
  }

  /** Nombre dans [0, 1), comme Math.random. */
  next(): number {
    const s = (this.state = (this.state + 0x6d2b79f5) >>> 0);
    let t = Math.imul(s ^ (s >>> 15), s | 1);
    t ^= t + Math.imul(t ^ (t >>> 7), t | 61);
    return ((t ^ (t >>> 14)) >>> 0) / 4294967296;
  }
}

/** Le hasard de la bataille en cours (remis à sa graine par StageBattle.reset). */
export const random = new Random();

/** Une graine au hasard pour une nouvelle bataille (seul endroit non déterministe). */
export const newSeed = () => (Math.random() * 4294967296) >>> 0;

/**
 * Empreinte (FNV-1a 32 bits) de tableaux typés : comparer deux simulations pas à pas.
 * Les nombres sont pris octet par octet, sans arrondi.
 */
export function fingerprint(arrays: ArrayBufferView[], hash = 0x811c9dc5): number {
  for (const a of arrays) {
    const bytes = new Uint8Array(a.buffer, a.byteOffset, a.byteLength);
    for (let i = 0; i < bytes.length; i++) hash = Math.imul(hash ^ bytes[i], 0x01000193);
  }
  return hash >>> 0;
}
