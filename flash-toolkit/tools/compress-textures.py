#!/usr/bin/env python3
"""
Convertit des images (AVIF, PNG…) en textures compressées pour la carte graphique : KTX2,
format BC7 (VK_FORMAT_BC7_UNORM_BLOCK), alpha prémultiplié, 5 niveaux de mipmap, chaque
niveau compressé en zlib (supercompression KTX2 n° 3, décompressée nativement par les
navigateurs avec DecompressionStream('deflate') et en Rust par flate2).

L'image est complétée (transparent, à droite et en bas) jusqu'à un multiple de 64 px : les
5 niveaux restent alignés sur les blocs BC7 de 4 × 4 et peuvent être copiés n'importe où
dans une page de texture alignée sur 64. Sa taille d'origine est notée dans les données
clé/valeur (« ew5.size » = « largeur hauteur »).

  python3 compress-textures.py <source> <destination>
    source : une image, ou un dossier (toutes ses images, sous-dossiers compris)
    destination : le .ktx2 à écrire, ou le dossier où recréer la même arborescence en .ktx2

  Epic War 5 HD : les originaux sont dans games/ew5/art/textures/ (sprites/, backgrounds/),
  le jeu lit les .ktx2 de games/ew5/rust/public/assets/ :
    python3 flash-toolkit/tools/compress-textures.py games/ew5/art/textures games/ew5/rust/public/assets
  (dépendances : pip install pillow pillow-avif-plugin etcpak numpy)
"""
import struct, sys, zlib
from pathlib import Path
import numpy as np
from PIL import Image
import etcpak

LEVELS = 5          # 4096 → 256 : assez pour dézoomer, et 64 = 4 << 4 garde l'alignement BC7
ALIGN = 4 << (LEVELS - 1)
VK_FORMAT_BC7_UNORM_BLOCK = 145
SUPERCOMPRESSION_ZLIB = 3
KTX2_ID = bytes([0xAB, 0x4B, 0x54, 0x58, 0x20, 0x32, 0x30, 0xBB, 0x0D, 0x0A, 0x1A, 0x0A])

def dfd_bc7() -> bytes:
    """Descripteur de format (Khronos Data Format) minimal pour BC7, alpha prémultiplié."""
    sample = struct.pack('<HBBI', 0, 127, 0, 0) + struct.pack('<II', 0, 0xFFFFFFFF)
    block_size = 24 + len(sample)
    body = struct.pack('<IHH', 0, 2, block_size)
    body += struct.pack('<BBBB', 12, 1, 1, 1)          # BC7, BT.709, linéaire, prémultiplié
    body += struct.pack('<BBBB', 3, 3, 0, 0)           # bloc de 4 × 4
    body += struct.pack('<8B', 16, 0, 0, 0, 0, 0, 0, 0)
    body += sample
    return struct.pack('<I', 4 + len(body)) + body

def kvd(key: str, value: str) -> bytes:
    kv = key.encode() + b'\0' + value.encode() + b'\0'
    data = struct.pack('<I', len(kv)) + kv
    return data + b'\0' * (-len(data) % 4)

def premultiplied(path: Path) -> np.ndarray:
    a = np.asarray(Image.open(path).convert('RGBA')).astype(np.float32)
    a[..., :3] *= a[..., 3:4] / 255
    return a

def encode(src: Path, dst: Path) -> tuple[int, int]:
    img = premultiplied(src)
    h, w = img.shape[:2]
    W, H = -(-w // ALIGN) * ALIGN, -(-h // ALIGN) * ALIGN
    lvl = np.zeros((H, W, 4), np.float32)
    lvl[:h, :w] = img
    levels = []
    for n in range(LEVELS):
        if n:  # moyenne de 2 × 2 sur des couleurs prémultipliées
            lvl = (lvl[0::2, 0::2] + lvl[1::2, 0::2] + lvl[0::2, 1::2] + lvl[1::2, 1::2]) / 4
        px = np.clip(np.round(lvl), 0, 255).astype(np.uint8)
        raw = etcpak.compress_bc7(px.tobytes(), px.shape[1], px.shape[0], None)
        levels.append((zlib.compress(raw, 9), len(raw)))
    dfd = dfd_bc7()
    kv = kvd('ew5.size', f'{w} {h}')
    header_size = 12 + 9 * 4 + 4 * 4 + 2 * 8
    index_size = LEVELS * 24
    dfd_off = header_size + index_size
    kvd_off = dfd_off + len(dfd)
    data_off = kvd_off + len(kv)
    data_off += -data_off % 8
    # données : du plus petit niveau au plus grand (ordre imposé par KTX2)
    offsets = [0] * LEVELS
    blob = b''
    for n in reversed(range(LEVELS)):
        offsets[n] = data_off + len(blob)
        blob += levels[n][0]
    out = KTX2_ID
    out += struct.pack('<9I', VK_FORMAT_BC7_UNORM_BLOCK, 1, W, H, 0, 0, 1, LEVELS, SUPERCOMPRESSION_ZLIB)
    out += struct.pack('<4I', dfd_off, len(dfd), kvd_off, len(kv)) + struct.pack('<2Q', 0, 0)
    for n in range(LEVELS):
        out += struct.pack('<3Q', offsets[n], len(levels[n][0]), levels[n][1])
    out += dfd + kv
    out += b'\0' * (data_off - len(out))
    out += blob
    dst.write_bytes(out)
    return len(out), W * H * 4

def main(args):
    if len(args) != 2:
        sys.exit(__doc__)
    src, dst = Path(args[0]), Path(args[1])
    if src.is_dir():
        jobs = [(p, dst / p.relative_to(src).with_suffix('.ktx2'))
                for p in sorted(src.rglob('*')) if p.suffix.lower() in ('.avif', '.png')]
    else:
        jobs = [(src, dst if dst.suffix == '.ktx2' else dst / src.with_suffix('.ktx2').name)]
    total = raw = 0
    for f, out in jobs:
        out.parent.mkdir(parents=True, exist_ok=True)
        size, rgba = encode(f, out)
        total += size; raw += rgba
        print(f'{out}  {size // 1024} Ko')
    print(f'{len(jobs)} textures : {total / 2**20:.1f} Mo sur disque (RGBA décompressé : {raw / 2**20:.0f} Mo)')

if __name__ == '__main__':
    main(sys.argv[1:])
