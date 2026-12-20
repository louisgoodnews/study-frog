#!/usr/bin/env python3
"""Write the platform icon files from the approved PNG artwork in packaging/.

    python3 scripts/package-icons.py ico  <png-dir> <out.ico>
    python3 scripts/package-icons.py icns <png-dir> <out.icns>

The PNGs are embedded unchanged (Windows Vista and later and macOS both accept PNG data inside
their containers), so no image library is needed. Only the sizes the containers can name are used;
a size with no matching PNG is skipped, and the script fails if nothing usable is found.
Sizes available in packaging/ are 16, 24, 32, 48 and 256 px: the macOS icon has no 512 or 1024 px
entry until a larger master is added (see docs/guides/RELEASING.md).
"""
import struct
import sys
from pathlib import Path

PNG_SIGNATURE = b"\x89PNG\r\n\x1a\n"

# ICNS type codes per pixel size (PNG payloads). Several codes share a size, for the @2x variants.
ICNS_TYPES = {
    16: [b"icp4"],
    32: [b"icp5", b"ic11"],
    64: [b"ic12"],
    128: [b"ic07"],
    256: [b"ic08", b"ic13"],
    512: [b"ic09", b"ic14"],
    1024: [b"ic10"],
}
ICO_SIZES = [16, 32, 48, 256]


def read_png(path: Path):
    """Return (width, height, bytes) for a PNG file, or None when it is not a PNG."""
    data = path.read_bytes()
    if data[:8] != PNG_SIGNATURE or data[12:16] != b"IHDR":
        return None
    width, height = struct.unpack(">II", data[16:24])
    return width, height, data


def collect(png_dir: Path):
    """Map each pixel size to the PNG data found for it (the first file in name order wins)."""
    found = {}
    for path in sorted(png_dir.glob("*.png")):
        info = read_png(path)
        if info is None or info[0] != info[1]:
            continue
        found.setdefault(info[0], info[2])
    return found


def write_ico(found, out: Path):
    sizes = [s for s in ICO_SIZES if s in found]
    if not sizes:
        sys.exit(f"package-icons: no PNG of {ICO_SIZES} px in the input directory")
    header = struct.pack("<HHH", 0, 1, len(sizes))
    offset = 6 + 16 * len(sizes)
    entries, payload = b"", b""
    for size in sizes:
        data = found[size]
        dim = 0 if size == 256 else size  # 0 stands for 256 in an ICO directory
        entries += struct.pack("<BBBBHHII", dim, dim, 0, 0, 1, 32, len(data), offset)
        offset += len(data)
        payload += data
    out.write_bytes(header + entries + payload)
    print(f"package-icons: {out} with {sizes} px")


def write_icns(found, out: Path):
    chunks = b""
    for size, codes in ICNS_TYPES.items():
        if size not in found:
            continue
        for code in codes:
            data = found[size]
            chunks += code + struct.pack(">I", len(data) + 8) + data
    if not chunks:
        sys.exit("package-icons: no PNG of the sizes ICNS can use in the input directory")
    out.write_bytes(b"icns" + struct.pack(">I", len(chunks) + 8) + chunks)
    print(f"package-icons: {out} with sizes {sorted(s for s in ICNS_TYPES if s in found)}")


def main(argv):
    if len(argv) != 4 or argv[1] not in ("ico", "icns"):
        sys.exit(__doc__)
    found = collect(Path(argv[2]))
    if not found:
        sys.exit(f"package-icons: no square PNG files in {argv[2]}")
    out = Path(argv[3])
    out.parent.mkdir(parents=True, exist_ok=True)
    (write_ico if argv[1] == "ico" else write_icns)(found, out)


if __name__ == "__main__":
    main(sys.argv)
