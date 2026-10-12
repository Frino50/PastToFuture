// Mise en place de la carte du monde et des zones (WorldMapScreen.vue), d'après les écrans
// worldmap_mc et worldmap_area1..4_mc du jeu d'origine.
//
// L'original dessinait tout dans une scène de 700 × 476 unités. La version HD pose la carte
// peinte (ui/backgrounds/world-map.avif, 16:9) en plein écran ; drapeaux, niveaux et portail
// gardent leur taille d'origine à l'échelle de la scène (stageScale) et restent ancrés au point
// de la carte peinte qui correspond à leur place d'origine, quelle que soit la forme de la fenêtre.

/** Scène du jeu d'origine. */
export const STAGE_W = 700;
export const STAGE_H = 476;
/** Échelle de la scène d'origine dans la fenêtre (taille des drapeaux, niveaux, textes). */
export const stageScale = (W: number, H: number) => Math.min(W / STAGE_W, H / STAGE_H);

/** Carte peinte : 16:9. */
export const MAP_RATIO = 16 / 9;

/**
 * Pied du mât de chaque drapeau de zone sur la carte peinte, en fraction de l'image (0 à 1,
 * depuis le coin haut gauche).
 *   1 : sud du continent de l'est (forêts) · 4 : nord du même continent (terres sombres)
 *   2 : continent désertique du nord-ouest · 3 : terres volcaniques du sud-ouest
 */
export const AREA_FLAGS: Record<number, [number, number]> = {
  1: [0.76, 0.72],
  2: [0.365, 0.4],
  3: [0.235, 0.8],
  4: [0.735, 0.46],
};
/** Drapeau du niveau bonus ajouté par la version HD. */
export const BONUS_FLAG: [number, number] = [0.52, 0.6];
/** Drapeau d'origine (ui/map/flag.avif) : 58 × 103 unités, pied du mât à 29 unités du bord gauche. */
export const FLAG = { w: 58, h: 103, footX: 29 };

/**
 * La carte peinte reprend la carte d'origine (1400 × 940 unités) : même hauteur, largeur réduite
 * à 83,78 % et décalée de 8,09 %, avec des marges peintes en plus à gauche et à droite.
 * Position sur la carte peinte (fractions 0 à 1) d'un point de la carte d'origine.
 */
const OLD_MAP = { w: 1400, h: 940, left: 0.0809, width: 0.8378 };
export const onMap = (x: number, y: number): [number, number] => [OLD_MAP.left + (OLD_MAP.width * x) / OLD_MAP.w, y / OLD_MAP.h];
/** Coin haut gauche du quart de carte que montrait chaque zone dans l'original (unités de la carte d'origine). */
export const AREA_ORIGIN: Record<number, [number, number]> = { 1: [700, 476.05], 2: [0, 0], 3: [0, 470], 4: [700, 0] };
/** Part de la hauteur de la carte visible dans une zone : la moitié, comme dans l'original. */
export const AREA_VIEW = 0.5;

/** Place des niveaux dans l'écran de chaque zone (unités de la scène d'origine). */
export const NODES: Record<number, Record<string, [number, number]>> = {
  1: { level1: [269.35, 260.05], level2: [373.1, 190.05], level3: [354.1, 54.05], extra1: [504.5, 157.05], trial1: [583.5, 332.05], extra2: [580.15, 54.05] },
  2: { level1: [638.1, 312.05], level2: [527.85, 192], level3: [430.85, 344.15], extra1: [159.1, 278.1], trial1: [214, 111], extra2: [463.85, 69.05] },
  3: { level1: [130, 200.95], level2: [261.75, 267.95], level3: [398.8, 310], extra1: [167.1, 304.95], trial1: [88.05, 89.9], extra2: [588.8, 89.9] },
  4: { level1: [434.05, 361.05], level2: [259.75, 337.05], level3: [136.1, 270.05], extra1: [285.1, 30], trial1: [263.1, 170.05], extra2: [456.05, 218.05], trial2: [569.85, 170.05] },
};
/** Portail de la zone 4 (ui/map/portal.avif) : boîte dans l'écran de la zone. */
export const PORTAL = { area: 4, x: 80, y: 208.05, w: 117, h: 116 };

export type NodeKind = 'level' | 'extra' | 'trial';
export const nodeKind = (button: string): NodeKind => (button.startsWith('trial') ? 'trial' : button.startsWith('extra') ? 'extra' : 'level');
/**
 * Images de l'animation d'un niveau (ui/map/level[-extra|-trial]-1..3.avif), boîte [x, y, l, h]
 * autour du point du niveau, et place du texte « CLEAR ! » (coin gauche, ligne de base).
 * L'animation joue 1, 2, 3, 2, chaque image 9 images Flash (22 par seconde).
 */
export const NODE_ART: Record<NodeKind, { images: string[]; boxes: [number, number, number, number][]; clear: [number, number] }> = {
  level: {
    images: ['level-1', 'level-2', 'level-3'],
    boxes: [[-22.15, -35, 45, 60], [-21.1, -33.75, 44, 59], [-22.25, -33, 45, 58]],
    clear: [-34, 28.65],
  },
  extra: {
    images: ['level-extra-1', 'level-extra-2', 'level-extra-3'],
    boxes: [[-21.5, -34.5, 50, 61], [-21.5, -33.5, 50, 60], [-21.5, -30.5, 50, 57]],
    clear: [-30, 28.65],
  },
  trial: {
    images: ['level-trial-1', 'level-trial-2', 'level-trial-3'],
    boxes: [[-40.5, -51, 81, 76], [-42.25, -49, 85, 74], [-43.25, -46, 89, 71]],
    clear: [-33, 30],
  },
};
export const NODE_FRAMES = [0, 1, 2, 1];
export const NODE_FRAME_S = 9 / 22;

/** Carte en plein écran (« cover »), centrée : position et taille affichées, en px. */
export function worldLayout(W: number, H: number) {
  const iw = Math.max(W, H * MAP_RATIO), ih = iw / MAP_RATIO;
  return { x: (W - iw) / 2, y: (H - ih) / 2, w: iw, h: ih };
}

/**
 * Carte d'une zone : la moitié de sa hauteur remplit l'écran (et au moins toute sa largeur),
 * centrée sur le quart de la zone, sans jamais montrer le bord de l'image. toScreen : point de
 * l'écran d'origine de la zone (unités de la scène) → px de la fenêtre.
 */
export function areaLayout(area: number, W: number, H: number) {
  const origin = AREA_ORIGIN[area];
  const ih = Math.max(H / AREA_VIEW, W / MAP_RATIO), iw = ih * MAP_RATIO;
  const center = onMap(origin[0] + STAGE_W / 2, origin[1] + STAGE_H / 2);
  const x = Math.min(0, Math.max(W - iw, W / 2 - center[0] * iw));
  const y = Math.min(0, Math.max(H - ih, H / 2 - center[1] * ih));
  const toScreen = (sx: number, sy: number): [number, number] => {
    const [u, v] = onMap(origin[0] + sx, origin[1] + sy);
    return [x + u * iw, y + v * ih];
  };
  return { x, y, w: iw, h: ih, toScreen };
}
