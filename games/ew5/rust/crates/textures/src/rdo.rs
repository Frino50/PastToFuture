//! Réduction d'entropie des blocs BC7 (RDO, comme l'« ERT » de bc7enc_rdo) : chaque bloc de
//! 16 octets est remplacé, quand l'image n'en souffre presque pas, par tout ou partie d'un bloc
//! déjà écrit (voisin de gauche ou du dessus). Les blocs deviennent des répétitions, que zstd
//! compresse ; le BC7 reste du BC7, lu tel quel par la carte graphique.
//!
//! Choix d'un bloc : coût = erreur + λ × octets nouveaux. Erreur : somme des carrés des écarts
//! avec l'image de référence (RGBA prémultiplié), comptée plus fort dans les blocs unis, où le
//! moindre écart se voit ; aucun pixel ne s'écarte de plus de `max_diff`.

/// Réglages : λ (plus grand : fichiers plus petits, image moins fidèle) et écart maximal d'une
/// composante d'un pixel.
#[derive(Clone, Copy, Debug)]
pub struct Rdo {
    pub lambda: f32,
    pub max_diff: u8,
}

/// Blocs précédents essayés sur la même ligne de blocs, et autour du bloc du dessus.
const LEFT: usize = 48;
const ABOVE: isize = 4;
/// Parties d'un bloc reprises d'un autre : la fin (les indices, à la fin dans tous les modes du
/// BC7) ou le début (mode et couleurs extrêmes), en octets.
const SPANS: [(usize, usize); 9] = [(0, 16), (4, 16), (6, 16), (8, 16), (10, 16), (12, 16), (0, 8), (0, 10), (0, 12)];
/// Octets que coûte, à peu près, une répétition pour zstd (distance et longueur).
const MATCH_COST: f32 = 3.0;

fn decode(block: &[u8]) -> [u8; 64] {
    let mut out = [0u8; 64];
    bcdec_rs::bc7(block, &mut out, 16);
    out
}

/// Écart d'un bloc décodé avec sa référence : somme des carrés, ou None si un pixel s'écarte trop.
fn error(px: &[u8; 64], reference: &[u8; 64], max_diff: u8) -> Option<f32> {
    let mut sum = 0u32;
    for (&a, &b) in px.iter().zip(reference) {
        let d = a.abs_diff(b);
        if d > max_diff {
            return None;
        }
        sum += u32::from(d) * u32::from(d);
    }
    Some(sum as f32)
}

/// Poids de l'erreur d'un bloc : plus fort quand ses pixels varient peu (écart type par composante).
fn smoothness(reference: &[u8; 64]) -> f32 {
    let mut worst = 0.0f32;
    for c in 0..4 {
        let vals = (0..16).map(|p| f32::from(reference[p * 4 + c]));
        let mean = vals.clone().sum::<f32>() / 16.0;
        let var = vals.map(|v| (v - mean) * (v - mean)).sum::<f32>() / 16.0;
        worst = worst.max(var.sqrt());
    }
    1.0 + 12.0 / (1.0 + worst)
}

/// Réduit l'entropie d'un niveau : `blocks` (16 octets par bloc, ligne par ligne, `bw` blocs par
/// ligne), `reference` : les pixels voulus de chaque bloc. Renvoie le nombre de blocs changés.
pub fn reduce(blocks: &mut [u8], reference: &[[u8; 64]], bw: usize, rdo: Rdo) -> usize {
    let n = blocks.len() / 16;
    let mut changed = 0;
    for i in 0..n {
        let refb = &reference[i];
        let current: [u8; 16] = blocks[i * 16..i * 16 + 16].try_into().expect("16 octets");
        let weight = smoothness(refb);
        // le bloc tel quel : 16 octets nouveaux
        let base_err = error(&decode(&current), refb, 255).unwrap_or(f32::MAX);
        let mut best = (base_err * weight + rdo.lambda * 16.0, current);
        let (x, y) = (i % bw, i / bw);
        let left = (1..=LEFT.min(x)).map(|k| i - k);
        let above = (-ABOVE..=ABOVE).filter_map(|dx| {
            let xx = x as isize + dx;
            (y > 0 && xx >= 0 && (xx as usize) < bw).then(|| (y - 1) * bw + xx as usize)
        });
        let sources: Vec<usize> = left.chain(above).collect();
        // déjà la répétition d'un voisin (fond transparent, aplat) : rien à gagner
        if sources.iter().any(|&j| blocks[j * 16..j * 16 + 16] == current) {
            continue;
        }
        for j in sources {
            let other = &blocks[j * 16..j * 16 + 16];
            for &(s, e) in &SPANS {
                if current[s..e] == other[s..e] {
                    continue;
                }
                let mut cand = current;
                cand[s..e].copy_from_slice(&other[s..e]);
                let fresh = (16 - (e - s)) as f32 + MATCH_COST;
                // borne : même sans erreur, ce candidat ne ferait pas mieux
                if rdo.lambda * fresh >= best.0 {
                    continue;
                }
                let Some(err) = error(&decode(&cand), refb, rdo.max_diff) else { continue };
                // jamais pire que le bloc d'origine de plus de la marge permise par λ
                let cost = err.max(base_err) * weight + rdo.lambda * fresh;
                if cost < best.0 {
                    best = (cost, cand);
                }
            }
        }
        if best.1 != current {
            blocks[i * 16..i * 16 + 16].copy_from_slice(&best.1);
            changed += 1;
        }
    }
    changed
}

/// Pixels de chaque bloc d'une image RGBA de `w` × `h` (multiples de 4).
pub fn blocks_of_image(px: &[u8], w: u32, h: u32) -> Vec<[u8; 64]> {
    let (bw, bh) = ((w / 4) as usize, (h / 4) as usize);
    let mut out = vec![[0u8; 64]; bw * bh];
    for (k, b) in out.iter_mut().enumerate() {
        let (bx, by) = (k % bw, k / bw);
        for y in 0..4 {
            let src = ((by * 4 + y) * w as usize + bx * 4) * 4;
            b[y * 16..y * 16 + 16].copy_from_slice(&px[src..src + 16]);
        }
    }
    out
}

/// Pixels de chaque bloc BC7 décodé.
pub fn blocks_of_bc7(blocks: &[u8]) -> Vec<[u8; 64]> {
    blocks.chunks_exact(16).map(decode).collect()
}
