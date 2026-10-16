//! Textures du jeu : KTX2, format BC7 (VK_FORMAT_BC7_UNORM_BLOCK), alpha prémultiplié, 5 niveaux
//! de mipmap, chaque niveau compressé en zstd (supercompression KTX2 n° 2). Le BC7 est fait par
//! l'encodeur d'Intel (`intel_tex_2`, livré compilé), puis rendu plus compressible (`rdo.rs`) :
//! des blocs presque identiques deviennent identiques, et zstd les range en répétitions.
//!
//! L'image est complétée (transparent, à droite et en bas) jusqu'à un multiple de 64 px : les 5
//! niveaux restent alignés sur les blocs BC7 de 4 × 4 et peuvent être copiés n'importe où dans
//! une page de texture alignée sur 64. Sa taille d'origine est notée dans les données clé/valeur
//! (« ew5.size » = « largeur hauteur »), que le jeu lit (`atlas::parse_ktx2`), et le réglage du
//! RDO dans « ew5.rdo ».
//!
//!   cargo run --release -p ew5-textures -- [--lambda λ] [--max-diff n] <source> <destination>
//!     source : une image PNG, une texture .ktx2, ou un dossier (tous ses PNG et .ktx2,
//!       sous-dossiers compris)
//!     destination : le .ktx2 à écrire, ou le dossier où recréer la même arborescence en .ktx2
//!       (le dossier source lui-même : les textures sont remplacées sur place)
//!     --lambda : force du RDO (défaut 200 ; 0 : pas de RDO), --max-diff : écart maximal d'une
//!       composante d'un pixel (défaut 24). Essais sur les assets du jeu (PSNR par rapport au
//!       BC7 d'avant) : λ = 200, −42 % et 44 dB au pire ; λ = 800, −59 % mais 36 dB au pire.
//!
//! Une texture `.ktx2` déjà faite (zlib, sans supercompression) est reprise sans repasser par le
//! PNG : son BC7 décodé sert de référence. Celles qui portent déjà « ew5.rdo » sont laissées
//! telles quelles : le RDO ne s'applique qu'une fois.
//!
//! Après chaque texture : l'écart entre le BC7 écrit et la référence (PSNR, en dB ; au-delà de
//! 40, invisible).

mod rdo;

use std::path::{Path, PathBuf};

use rayon::prelude::*;
use rdo::Rdo;

const LEVELS: usize = 5;
/// 4 << (LEVELS − 1) : le plus petit niveau reste un multiple du bloc BC7.
const ALIGN: u32 = 4 << (LEVELS - 1);
const VK_FORMAT_BC7_UNORM_BLOCK: u32 = 145;
const SUPERCOMPRESSION_ZSTD: u32 = 2;
const SUPERCOMPRESSION_ZLIB: u32 = 3;
const ZSTD_LEVEL: i32 = 19;
const KTX2_ID: [u8; 12] = [0xAB, 0x4B, 0x54, 0x58, 0x20, 0x32, 0x30, 0xBB, 0x0D, 0x0A, 0x1A, 0x0A];

/// Descripteur de format (Khronos Data Format) minimal pour BC7, alpha prémultiplié.
fn dfd_bc7() -> Vec<u8> {
    let mut sample = Vec::new();
    sample.extend(0u16.to_le_bytes());
    sample.extend([127u8, 0]);
    sample.extend(0u32.to_le_bytes());
    sample.extend(0u32.to_le_bytes());
    sample.extend(0xFFFF_FFFFu32.to_le_bytes());
    let block_size = 24 + sample.len() as u16;
    let mut body = Vec::new();
    body.extend(0u32.to_le_bytes());
    body.extend(2u16.to_le_bytes());
    body.extend(block_size.to_le_bytes());
    body.extend([12, 1, 1, 1]); // BC7, BT.709, linéaire, prémultiplié
    body.extend([3, 3, 0, 0]); // bloc de 4 × 4
    body.extend([16, 0, 0, 0, 0, 0, 0, 0]);
    body.extend(sample);
    let mut out = (4 + body.len() as u32).to_le_bytes().to_vec();
    out.extend(body);
    out
}

/// Une donnée clé/valeur, complétée à un multiple de 4 octets.
fn kvd(key: &str, value: &str) -> Vec<u8> {
    let kv = [key.as_bytes(), b"\0", value.as_bytes(), b"\0"].concat();
    let mut out = (kv.len() as u32).to_le_bytes().to_vec();
    out.extend(kv);
    out.resize(out.len().div_ceil(4) * 4, 0);
    out
}

/// PNG → RGBA en couleurs prémultipliées (flottants 0..255), largeur, hauteur.
fn premultiplied(path: &Path) -> Result<(Vec<f32>, u32, u32), String> {
    let file = std::fs::File::open(path).map_err(|e| e.to_string())?;
    let mut decoder = png::Decoder::new(std::io::BufReader::new(file));
    decoder.set_transformations(png::Transformations::EXPAND | png::Transformations::ALPHA | png::Transformations::STRIP_16);
    let mut reader = decoder.read_info().map_err(|e| e.to_string())?;
    let mut buf = vec![0; reader.output_buffer_size().ok_or("image trop grande")?];
    let info = reader.next_frame(&mut buf).map_err(|e| e.to_string())?;
    let (w, h) = (info.width, info.height);
    let n = (w * h) as usize;
    let mut rgba = Vec::with_capacity(n * 4);
    match info.color_type {
        png::ColorType::Rgba => rgba.extend(buf[..n * 4].iter().map(|&v| f32::from(v))),
        png::ColorType::GrayscaleAlpha => {
            for p in buf[..n * 2].as_chunks::<2>().0 {
                let (g, a) = (f32::from(p[0]), f32::from(p[1]));
                rgba.extend([g, g, g, a]);
            }
        }
        other => return Err(format!("format PNG non pris en charge : {other:?}")),
    }
    for p in rgba.as_chunks_mut::<4>().0 {
        let a = p[3] / 255.0;
        for c in &mut p[..3] {
            *c *= a;
        }
    }
    Ok((rgba, w, h))
}

/// Niveau de mipmap : flottants → octets (arrondis), compressé en BC7.
fn bc7(level: &[f32], w: u32, h: u32) -> (Vec<u8>, Vec<u8>) {
    let px: Vec<u8> = level.iter().map(|&v| v.round().clamp(0.0, 255.0) as u8).collect();
    let opaque = px.as_chunks::<4>().0.iter().all(|p| p[3] == 255);
    let settings = if opaque {
        intel_tex_2::bc7::opaque_basic_settings()
    } else {
        intel_tex_2::bc7::alpha_basic_settings()
    };
    let surface = intel_tex_2::RgbaSurface {
        data: &px,
        width: w,
        height: h,
        stride: w * 4,
    };
    (intel_tex_2::bc7::compress_blocks(&settings, &surface), px)
}

/// PSNR (dB) entre les blocs BC7 décodés et leur référence, sur la partie `w0 × h0` du niveau
/// (`bw` blocs par ligne).
fn psnr(blocks: &[u8], reference: &[[u8; 64]], bw: usize, w0: u32, h0: u32) -> f64 {
    let (mut sum, mut n) = (0.0f64, 0u64);
    let mut out = [0u8; 64];
    for (i, block) in blocks.as_chunks::<16>().0.iter().enumerate() {
        let (bx, by) = ((i % bw) as u32 * 4, (i / bw) as u32 * 4);
        if bx >= w0 || by >= h0 {
            continue;
        }
        bcdec_rs::bc7(block, &mut out, 16);
        for y in 0..4 {
            for x in 0..4 {
                if bx + x >= w0 || by + y >= h0 {
                    continue;
                }
                for c in 0..4 {
                    let at = (y * 16 + x * 4 + c) as usize;
                    let e = f64::from(out[at]) - f64::from(reference[i][at]);
                    sum += e * e;
                }
                n += 4;
            }
        }
    }
    let mse = sum / n.max(1) as f64;
    if mse == 0.0 {
        f64::INFINITY
    } else {
        10.0 * (255.0 * 255.0 / mse).log10()
    }
}

/// Texture à écrire : taille complétée, taille de l'image, niveaux BC7 (du plus grand au plus
/// petit) et pixels voulus de chacun de leurs blocs.
struct Levels {
    pw: u32,
    ph: u32,
    w: u32,
    h: u32,
    blocks: Vec<Vec<u8>>,
    reference: Vec<Vec<[u8; 64]>>,
}

/// PNG → niveaux BC7 (moyenne de 2 × 2 sur des couleurs prémultipliées pour chaque mipmap).
fn from_png(src: &Path) -> Result<Levels, String> {
    let (img, w, h) = premultiplied(src)?;
    let (pw, ph) = (w.div_ceil(ALIGN) * ALIGN, h.div_ceil(ALIGN) * ALIGN);
    let mut level = vec![0.0f32; (pw * ph * 4) as usize];
    for y in 0..h as usize {
        let row = y * w as usize * 4;
        level[y * pw as usize * 4..][..w as usize * 4].copy_from_slice(&img[row..row + w as usize * 4]);
    }
    let (mut lw, mut lh) = (pw, ph);
    let (mut blocks, mut reference) = (Vec::new(), Vec::new());
    for n in 0..LEVELS {
        if n > 0 {
            let (nw, nh) = (lw / 2, lh / 2);
            let mut half = vec![0.0f32; (nw * nh * 4) as usize];
            for y in 0..nh as usize {
                for x in 0..nw as usize {
                    for c in 0..4 {
                        let at = |xx: usize, yy: usize| level[(yy * lw as usize + xx) * 4 + c];
                        half[(y * nw as usize + x) * 4 + c] =
                            (at(2 * x, 2 * y) + at(2 * x, 2 * y + 1) + at(2 * x + 1, 2 * y) + at(2 * x + 1, 2 * y + 1)) / 4.0;
                    }
                }
            }
            (level, lw, lh) = (half, nw, nh);
        }
        let (raw, px) = bc7(&level, lw, lh);
        blocks.push(raw);
        reference.push(rdo::blocks_of_image(&px, lw, lh));
    }
    Ok(Levels {
        pw,
        ph,
        w,
        h,
        blocks,
        reference,
    })
}

/// Niveaux d'une texture `.ktx2` déjà faite (sans supercompression, zlib ou zstd) ; leur BC7
/// décodé sert de référence. Err(None) : elle porte déjà le RDO.
fn from_ktx2(src: &Path) -> Result<Levels, Option<String>> {
    let b = std::fs::read(src).map_err(|e| Some(e.to_string()))?;
    if b.len() < 80 || b[..12] != KTX2_ID {
        return Err(Some("pas une texture KTX2".into()));
    }
    let u32_at = |o: usize| u32::from_le_bytes(b[o..o + 4].try_into().unwrap());
    let u64_at = |o: usize| u64::from_le_bytes(b[o..o + 8].try_into().unwrap()) as usize;
    let (format, pw, ph, level_count, scheme) = (u32_at(12), u32_at(20), u32_at(24), u32_at(40), u32_at(44));
    if format != VK_FORMAT_BC7_UNORM_BLOCK {
        return Err(Some("pas en BC7".into()));
    }
    let (mut w, mut h) = (pw, ph);
    let (kvd_off, kvd_len) = (u32_at(56) as usize, u32_at(60) as usize);
    let mut o = kvd_off;
    while o < kvd_off + kvd_len {
        let len = u32_at(o) as usize;
        let kv = String::from_utf8_lossy(&b[o + 4..o + 4 + len]).to_string();
        let mut parts = kv.split('\0');
        match parts.next() {
            Some("ew5.size") => {
                let mut wh = parts.next().unwrap_or("").split(' ').map(|v| v.parse::<u32>().unwrap_or(0));
                w = wh.next().unwrap_or(pw);
                h = wh.next().unwrap_or(ph);
            }
            Some("ew5.rdo") => return Err(None),
            _ => {}
        }
        o += 4 + len + ((4 - (4 + len) % 4) % 4);
    }
    let mut blocks = Vec::new();
    for n in 0..level_count.max(1) as usize {
        let at = 80 + n * 24;
        let data = &b[u64_at(at)..u64_at(at) + u64_at(at + 8)];
        blocks.push(match scheme {
            0 => data.to_vec(),
            SUPERCOMPRESSION_ZSTD => zstd::decode_all(data).map_err(|e| Some(e.to_string()))?,
            SUPERCOMPRESSION_ZLIB => {
                miniz_oxide::inflate::decompress_to_vec_zlib(data).map_err(|e| Some(format!("zlib : {e:?}")))?
            }
            s => return Err(Some(format!("supercompression {s} non prise en charge"))),
        });
    }
    let reference = blocks.iter().map(|l| rdo::blocks_of_bc7(l)).collect();
    Ok(Levels {
        pw,
        ph,
        w,
        h,
        blocks,
        reference,
    })
}

/// RDO sur chaque niveau, zstd, puis écrit `dst`. Renvoie la taille sur disque et le PSNR du
/// premier niveau.
fn write(mut t: Levels, dst: &Path, rdo: Option<Rdo>) -> Result<(usize, f64), String> {
    if let Some(rdo) = rdo {
        for (n, (blocks, reference)) in t.blocks.iter_mut().zip(&t.reference).enumerate() {
            rdo::reduce(blocks, reference, ((t.pw >> n) / 4) as usize, rdo);
        }
    }
    let quality = psnr(&t.blocks[0], &t.reference[0], (t.pw / 4) as usize, t.w, t.h);
    let levels: Vec<(Vec<u8>, usize)> = t
        .blocks
        .iter()
        .map(|raw| zstd::bulk::compress(raw, ZSTD_LEVEL).map(|z| (z, raw.len())))
        .collect::<Result<_, _>>()
        .map_err(|e| e.to_string())?;
    let count = levels.len();
    let dfd = dfd_bc7();
    let mut kv = kvd("ew5.size", &format!("{} {}", t.w, t.h));
    if let Some(rdo) = rdo {
        kv.extend(kvd("ew5.rdo", &format!("{} {}", rdo.lambda, rdo.max_diff)));
    }
    let header_size = 12 + 9 * 4 + 4 * 4 + 2 * 8;
    let index_size = count * 24;
    let dfd_off = header_size + index_size;
    let kvd_off = dfd_off + dfd.len();
    let data_off = (kvd_off + kv.len()).div_ceil(8) * 8;
    // données : du plus petit niveau au plus grand (ordre imposé par KTX2)
    let mut offsets = vec![0usize; count];
    let mut blob: Vec<u8> = Vec::new();
    for n in (0..count).rev() {
        offsets[n] = data_off + blob.len();
        blob.extend(&levels[n].0);
    }
    let mut out = KTX2_ID.to_vec();
    for v in [VK_FORMAT_BC7_UNORM_BLOCK, 1, t.pw, t.ph, 0, 0, 1, count as u32, SUPERCOMPRESSION_ZSTD] {
        out.extend(v.to_le_bytes());
    }
    for v in [dfd_off, dfd.len(), kvd_off, kv.len()] {
        out.extend((v as u32).to_le_bytes());
    }
    out.extend([0u8; 16]);
    for n in 0..count {
        for v in [offsets[n], levels[n].0.len(), levels[n].1] {
            out.extend((v as u64).to_le_bytes());
        }
    }
    out.extend(dfd);
    out.extend(kv);
    out.resize(data_off, 0);
    out.extend(blob);
    if let Some(parent) = dst.parent() {
        std::fs::create_dir_all(parent).map_err(|e| e.to_string())?;
    }
    std::fs::write(dst, &out).map_err(|e| e.to_string())?;
    Ok((out.len(), quality))
}

/// Tous les PNG et .ktx2 d'un dossier, sous-dossiers compris, triés.
fn sources(dir: &Path, out: &mut Vec<PathBuf>) -> std::io::Result<()> {
    for e in std::fs::read_dir(dir)? {
        let p = e?.path();
        if p.is_dir() {
            sources(&p, out)?;
        } else if p.extension().is_some_and(|x| x.eq_ignore_ascii_case("png") || x.eq_ignore_ascii_case("ktx2")) {
            out.push(p);
        }
    }
    Ok(())
}

fn usage() -> ! {
    eprintln!("usage : ew5-textures [--lambda λ] [--max-diff n] <image.png | texture.ktx2 | dossier> <sortie.ktx2 | dossier>");
    std::process::exit(2);
}

fn main() {
    let mut args: Vec<String> = std::env::args().skip(1).collect();
    let mut rdo = Rdo {
        lambda: 200.0,
        max_diff: 24,
    };
    while args.first().is_some_and(|a| a.starts_with("--")) {
        let flag = args.remove(0);
        let value = if args.is_empty() { usage() } else { args.remove(0) };
        match flag.as_str() {
            "--lambda" => rdo.lambda = value.parse().unwrap_or_else(|_| usage()),
            "--max-diff" => rdo.max_diff = value.parse().unwrap_or_else(|_| usage()),
            _ => usage(),
        }
    }
    let [src, dst] = args.as_slice() else { usage() };
    let (src, dst) = (PathBuf::from(src), PathBuf::from(dst));
    let rdo = (rdo.lambda > 0.0).then_some(rdo);
    let jobs: Vec<(PathBuf, PathBuf)> = if src.is_dir() {
        let mut files = Vec::new();
        if let Err(e) = sources(&src, &mut files) {
            eprintln!("{} : {e}", src.display());
            std::process::exit(1);
        }
        files.sort();
        files
            .into_iter()
            .map(|f| {
                let out = dst.join(f.strip_prefix(&src).expect("fichier du dossier")).with_extension("ktx2");
                (f, out)
            })
            .collect()
    } else if dst.extension().is_some_and(|x| x == "ktx2") {
        vec![(src.clone(), dst.clone())]
    } else {
        vec![(
            src.clone(),
            dst.join(src.file_name().expect("nom du fichier")).with_extension("ktx2"),
        )]
    };
    // chaque texture sur un cœur ; les résultats s'affichent dans l'ordre
    let results: Vec<(usize, Result<Option<(usize, usize, f64)>, String>)> = jobs
        .par_iter()
        .map(|(f, out)| {
            let before = std::fs::metadata(out).map_or(0, |m| m.len() as usize);
            let levels = if f.extension().is_some_and(|x| x.eq_ignore_ascii_case("ktx2")) {
                match from_ktx2(f) {
                    Ok(l) => l,
                    Err(None) => return (before, Ok(None)),
                    Err(Some(e)) => return (before, Err(e)),
                }
            } else {
                match from_png(f) {
                    Ok(l) => l,
                    Err(e) => return (before, Err(e)),
                }
            };
            (before, write(levels, out, rdo).map(|(size, q)| Some((before, size, q))))
        })
        .collect();
    let (mut before_total, mut after_total, mut failed) = (0usize, 0usize, false);
    for ((f, out), (before, r)) in jobs.iter().zip(results) {
        match r {
            Ok(Some((before, size, q))) => {
                before_total += before;
                after_total += size;
                println!("{}  {} Ko → {} Ko, PSNR {q:.1} dB", out.display(), before / 1024, size / 1024);
            }
            Ok(None) => {
                before_total += before;
                after_total += before;
                println!("{}  déjà en RDO, laissée telle quelle", f.display());
            }
            Err(e) => {
                eprintln!("{} : {e}", f.display());
                failed = true;
            }
        }
    }
    println!(
        "{} textures : {:.1} Mo → {:.1} Mo",
        jobs.len(),
        before_total as f64 / 1048576.0,
        after_total as f64 / 1048576.0
    );
    if failed {
        std::process::exit(1);
    }
}
