// Outils SVG partagés (extract-ui, upscale-hd).

/**
 * Allège le SVG de ffdec sans changer le rendu : attributs ffdec, largeur / hauteur
 * répétées sur chaque lettre (<use>), matrices identité, zéros inutiles, espaces.
 */
export function minifySvg(svg) {
  return svg
    .replace(/<\?xml[^>]*\?>\s*/, '')
    .replace(/\s+xmlns:ffdec="[^"]*"/g, '')
    .replace(/\s+ffdec:[\w-]+="[^"]*"/g, '')
    // images agrandies en lissé plutôt qu'en gros pixels (écrans plus grands que 700 px)
    .replace(/\s*style="image-rendering:optimizeSpeed; image-rendering:pixelated"/g, '')
    .replace(/(<use\b[^>]*?)\s+height="[^"]*"/g, '$1')
    .replace(/(<use\b[^>]*?)\s+width="[^"]*"/g, '$1')
    .replace(/\s+transform="matrix\(1\.0, 0\.0, 0\.0, 1\.0, 0\.0, 0\.0\)"/g, '')
    .replace(/matrix\(([^)]*)\)/g, (_, a) => `matrix(${a.split(',').map((v) => String(Number(v))).join(' ')})`)
    .replace(/(\d)\.0(?![\d])/g, '$1')
    .replace(/>\s+</g, '><')
    .trim();
}
