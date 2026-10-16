//! Images PNG → textures du jeu : KTX2, format BC7 (VK_FORMAT_BC7_UNORM_BLOCK), alpha
//! prémultiplié, 5 niveaux de mipmap, chaque niveau compressé en zlib (supercompression KTX2
//! n° 3). Même format que `flash-toolkit/tools/compress-textures.py`, sans Python : le BC7 est
//! fait par l'encodeur d'Intel (`intel_tex_2`, livré compilé).
//!
//! L'image est complétée (transparent, à droite et en bas) jusqu'à un multiple de 64 px : les 5
//! niveaux restent alignés sur les blocs BC7 de 4 × 4 et peuvent être copiés n'importe où dans
//! une page de texture alignée sur 64. Sa taille d'origine est notée dans les données clé/valeur
//! (« ew5.size » = « largeur hauteur »), que le jeu lit (`atlas::parse_ktx2`).
//!
//!   cargo run --release -p ew5-textures -- <source> <destination>
//!     source : une image PNG, ou un dossier (tous ses PNG, sous-dossiers compris)
//!     destination : le .ktx2 à écrire, ou le dossier où recréer la même arborescence en .ktx2
//!
//! Après chaque texture : l'écart entre le BC7 décompressé et l'image (PSNR, en dB ; au-delà de
//! 40, invisible).

use std::path::{Path, PathBuf};

const LEVELS: usize = 5;
/// 4 << (LEVELS − 1) : le plus petit niveau reste un multiple du bloc BC7.
const ALIGN: u32 = 4 << (LEVELS - 1);
const VK_FORMAT_BC7_UNORM_BLOCK: u32 = 145;
const SUPERCOMPRESSION_ZLIB: u32 = 3;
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

/// PSNR (dB) entre le BC7 décompressé et les pixels qu'il code, sur la partie `w0 × h0`.
fn psnr(blocks: &[u8], px: &[u8], w: u32, w0: u32, h0: u32) -> f64 {
    let bw = (w / 4) as usize;
    let mut out = [0u8; 64];
    let (mut sum, mut n) = (0.0f64, 0u64);
    for (i, block) in blocks.as_chunks::<16>().0.iter().enumerate() {
        let (bx, by) = ((i % bw) as u32 * 4, (i / bw) as u32 * 4);
        if bx >= w0 || by >= h0 {
            continue;
        }
        bcdec_rs::bc7(block, &mut out, 16);
        for y in 0..4 {
            for x in 0..4 {
                let (gx, gy) = (bx + x, by + y);
                if gx >= w0 || gy >= h0 {
                    continue;
                }
                let s = ((gy * w + gx) * 4) as usize;
                let d = (y * 16 + x * 4) as usize;
                for c in 0..4 {
                    let e = f64::from(out[d + c]) - f64::from(px[s + c]);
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

/// Écrit la texture de `src` dans `dst` ; renvoie sa taille sur disque, la taille RGBA de la
/// page et le PSNR du premier niveau.
fn encode(src: &Path, dst: &Path) -> Result<(usize, u64, f64), String> {
    let (img, w, h) = premultiplied(src)?;
    let (pw, ph) = (w.div_ceil(ALIGN) * ALIGN, h.div_ceil(ALIGN) * ALIGN);
    let mut level = vec![0.0f32; (pw * ph * 4) as usize];
    for y in 0..h as usize {
        let row = y * w as usize * 4;
        level[y * pw as usize * 4..][..w as usize * 4].copy_from_slice(&img[row..row + w as usize * 4]);
    }
    let (mut lw, mut lh) = (pw, ph);
    let mut levels: Vec<(Vec<u8>, usize)> = Vec::new();
    let mut quality = 0.0;
    for n in 0..LEVELS {
        if n > 0 {
            // moyenne de 2 × 2 sur des couleurs prémultipliées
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
        if n == 0 {
            quality = psnr(&raw, &px, lw, w, h);
        }
        levels.push((miniz_oxide::deflate::compress_to_vec_zlib(&raw, 9), raw.len()));
    }
    let dfd = dfd_bc7();
    let kv = kvd("ew5.size", &format!("{w} {h}"));
    let header_size = 12 + 9 * 4 + 4 * 4 + 2 * 8;
    let index_size = LEVELS * 24;
    let dfd_off = header_size + index_size;
    let kvd_off = dfd_off + dfd.len();
    let data_off = (kvd_off + kv.len()).div_ceil(8) * 8;
    // données : du plus petit niveau au plus grand (ordre imposé par KTX2)
    let mut offsets = [0usize; LEVELS];
    let mut blob: Vec<u8> = Vec::new();
    for n in (0..LEVELS).rev() {
        offsets[n] = data_off + blob.len();
        blob.extend(&levels[n].0);
    }
    let mut out = KTX2_ID.to_vec();
    for v in [VK_FORMAT_BC7_UNORM_BLOCK, 1, pw, ph, 0, 0, 1, LEVELS as u32, SUPERCOMPRESSION_ZLIB] {
        out.extend(v.to_le_bytes());
    }
    for v in [dfd_off, dfd.len(), kvd_off, kv.len()] {
        out.extend((v as u32).to_le_bytes());
    }
    out.extend([0u8; 16]);
    for n in 0..LEVELS {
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
    Ok((out.len(), u64::from(pw) * u64::from(ph) * 4, quality))
}

/// Tous les PNG d'un dossier, sous-dossiers compris, triés.
fn pngs(dir: &Path, out: &mut Vec<PathBuf>) -> std::io::Result<()> {
    for e in std::fs::read_dir(dir)? {
        let p = e?.path();
        if p.is_dir() {
            pngs(&p, out)?;
        } else if p.extension().is_some_and(|x| x.eq_ignore_ascii_case("png")) {
            out.push(p);
        }
    }
    Ok(())
}

fn main() {
    let args: Vec<PathBuf> = std::env::args_os().skip(1).map(PathBuf::from).collect();
    let [src, dst] = args.as_slice() else {
        eprintln!("usage : ew5-textures <image.png | dossier> <sortie.ktx2 | dossier>");
        std::process::exit(2);
    };
    let jobs: Vec<(PathBuf, PathBuf)> = if src.is_dir() {
        let mut files = Vec::new();
        if let Err(e) = pngs(src, &mut files) {
            eprintln!("{} : {e}", src.display());
            std::process::exit(1);
        }
        files.sort();
        files
            .into_iter()
            .map(|f| {
                let out = dst.join(f.strip_prefix(src).expect("fichier du dossier")).with_extension("ktx2");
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
    let (mut total, mut raw) = (0usize, 0u64);
    for (f, out) in &jobs {
        match encode(f, out) {
            Ok((size, rgba, q)) => {
                total += size;
                raw += rgba;
                println!("{}  {} Ko, PSNR {q:.1} dB", out.display(), size / 1024);
            }
            Err(e) => {
                eprintln!("{} : {e}", f.display());
                std::process::exit(1);
            }
        }
    }
    println!(
        "{} textures : {:.1} Mo sur disque (RGBA décompressé : {:.0} Mo)",
        jobs.len(),
        total as f64 / 1048576.0,
        raw as f64 / 1048576.0
    );
}
