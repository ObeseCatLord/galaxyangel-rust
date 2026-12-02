#!/usr/bin/env python3
# -*- coding: utf-8 -*-
"""
probe_hub.py -- read-only probe for the GAmake/IPF container hub.

Purpose
-------
Re-runnable, non-destructive byte analysis of the game data containers in
D:\\ga\\Dat.  It NEVER writes to the input directory and never unpacks
anything to disk: it only reads bytes, computes offsets, and prints
conclusions as text.

Usage
-----
    python tools/probe_hub.py                 # full report on all .pak
    python tools/probe_hub.py --pak path      # one archive
    python tools/probe_hub.py --raw 0x0 0x100 # hex dump of one archive head
    python tools/probe_hub.py --entry 3       # dump one entry's payload head

Layout discovered by this tool (see docs/02-\u5bb9\u5668\u683c\u5f0f\u89c4\u683c.md):

    IPF index (.pak)          "IPF " + uint32 LE count
                              + count * { uint32 hash, uint32 offset, uint32 size }
    data volume (p00..pNN)    raw bytes, or 'Z0' deflate block

Reference implementation (read only):
    E:\\\u6c49\u5316\\GARbro-Mod\\GARbro-Mod\\Legacy\\Broccoli\\ArcP00.cs
"""

import argparse
import os
import struct
import sys
import zlib
from collections import Counter

DAT = r"D:\ga\Dat"


# --------------------------------------------------------------------------
# low level helpers
# --------------------------------------------------------------------------
def read(path, off=0, n=None):
    """Read n bytes at off. Returns bytes. Never writes."""
    with open(path, "rb") as f:
        f.seek(off)
        return f.read(n) if n is not None else f.read()


def u32le(b, o=0):
    return struct.unpack_from("<I", b, o)[0]


def u32be(b, o=0):
    return struct.unpack_from(">I", b, o)[0]


def u16le(b, o=0):
    return struct.unpack_from("<H", b, o)[0]


def volume_of(offset_word):
    """ArcP00.cs: entry.Offset >> 28 selects the split part p{nn}."""
    return offset_word >> 28


def local_of(offset_word):
    """ArcP00.cs: entry.Offset & 0xFFFFFFF is the absolute offset inside the part."""
    return offset_word & 0x0FFFFFFF


def part_path(pak_path, vol):
    base = os.path.splitext(pak_path)[0]
    return "%s.p%02d" % (base, vol)


# --------------------------------------------------------------------------
# IPF index
# --------------------------------------------------------------------------
def parse_ipf(pak_path, limit=None):
    """Parse an 'IPF ' index. Returns (count, entries) or None if not IPF."""
    size = os.path.getsize(pak_path)
    head = read(pak_path, 0, 8)
    if len(head) < 8 or head[:4] != b"IPF ":
        return None
    count = u32le(head, 4)
    need = 8 + 12 * count
    entries = []
    raw = read(pak_path, 0, min(need, size))
    for i in range(count if limit is None else min(count, limit)):
        base = 8 + 12 * i
        if base + 12 > len(raw):
            break
        h, o, s = struct.unpack_from("<III", raw, base)
        entries.append({"index": i, "hash": h, "off_word": o,
                        "vol": volume_of(o), "local": local_of(o), "size": s})
    return {"count": count, "need_size": need, "file_size": size,
            "entries": entries, "truncated": need != size}


def entry_class(part, local, size):
    """Classify one entry by its first bytes inside the data volume.
    Mirrors P00Opener.DetectEntryType but reports, not decodes."""
    if size < 0x0A:
        return "tiny", b""
    try:
        sig = read(part, local, min(size, 0x20))
    except OSError:
        return "MISSING-VOLUME", b""
    if len(sig) < 4:
        return "short", sig
    magic16 = u16le(sig, 0)
    if magic16 == 0x305A:      # 'Z0'
        return "Z0", sig
    if magic16 == 0x315A:      # 'Z1'
        return "Z1", sig
    return "raw:" + repr(sig[:4]), sig


def detect_filetype(sig):
    """Tiny magic sniff for the raw (uncompressed) case, for reporting only."""
    table = [
        (b"\x89PNG", "PNG"), (b"BM", "BMP"), (b"RIFF", "RIFF/WAV|WEBP"),
        (b"OggS", "OGG"), (b"\xff\xd8\xff", "JPEG"), (b"gcf\x00", "GCP"),
        (b"GCP", "GCP?"), (b"GPK", "GPK"), (b"PAC", "PAC"), (b"PSB", "PSB"),
        (b"PK\x03\x04", "ZIP"), (b"bned", "BNED"), (b"BIP", "BIP"),
        (b"OggV", "OGG"), (b"\x00\x00\x01\xba", "MPEG-PS"),
        (b"ID3", "MP3"), (b"LWF", "LWF"), (b"tga", "TGA?"),
        (b"<", "XML/TXT"), (b"\xef\xbb\xbf", "UTF8-BOM"),
    ]
    for magic, name in table:
        if sig.startswith(magic):
            return name
    # printable ascii heuristic for scripts
    printable = sum(1 for c in sig[:16] if 0x20 <= c < 0x7F or c in (9, 10, 13))
    if printable >= 14:
        return "ASCII-ish"
    return "?"


def probe_z0(part, local, size):
    """Analyse the 10-byte 'Z0' block header. Returns dict or None.

    Measured layout (verified on all 7200 Z0 blocks in D:\\ga\\Dat):

        +0x00  char[2]   "Z0"                (0x5A 0x30)
        +0x02  uint32 BE original_size       decoded length (may exceed 65535)
        +0x06  uint32 BE crc32               CRC-32 (IEEE) of decoded bytes
        +0x0A  ...       raw deflate         zlib wbits = -15, NO zlib header

    Note: there is NO version/flag field.  The two "middle" fields are back to
    back: 4 bytes of size then 4 bytes of CRC.  Reading +0x02 as uint16 and
    +0x04 as uint32 is WRONG -- it silently passes for small payloads (because
    the high 16 bits of the size are zero) and fails for anything over 64 KiB.
    """
    hdr = read(part, local, 10)
    if len(hdr) < 10 or u16le(hdr, 0) != 0x305A:
        return None
    return {
        "magic": hdr[0:2],
        "original_size": u32be(hdr, 2),
        "crc32": u32be(hdr, 6),
        "raw": hdr,
    }


def try_inflate(part, local, size, skip):
    """Try raw-deflate after `skip` bytes. Returns (ok, outlen, first32)."""
    try:
        blob = read(part, local + skip, size - skip)
    except OSError:
        return False, 0, b""
    for wbits in (-15, 15, 31):
        try:
            out = zlib.decompressobj(wbits).decompress(blob)
            if out:
                return True, len(out), out[:32]
        except zlib.error:
            continue
    return False, 0, b""


# --------------------------------------------------------------------------
# reports
# --------------------------------------------------------------------------
def report_pak(pak_path, verbose=False):
    name = os.path.basename(pak_path)
    size = os.path.getsize(pak_path)
    print("=" * 78)
    print("%s   size=%d" % (name, size))
    ipf = parse_ipf(pak_path)
    if ipf is None:
        head = read(pak_path, 0, 64)
        print("  NOT an IPF index. first 64 bytes:")
        print("  " + head.hex(" "))
        report_non_ipf(pak_path)
        return

    print("  header: sig=%r count=%d  (8 + 12*count = %d, actual %d, %s)"
          % (read(pak_path, 0, 4), ipf["count"], ipf["need_size"], size,
             "EXACT" if ipf["need_size"] == size else "MISMATCH"))

    vols = Counter(e["vol"] for e in ipf["entries"])
    print("  volume distribution (offset>>28): %s"
          % ", ".join("p%02d=%d" % (v, c) for v, c in sorted(vols.items())))

    # volume existence check
    for v in sorted(vols):
        p = part_path(pak_path, v)
        print("    p%02d: %s%s" % (v, "exists" if os.path.exists(p) else "MISSING",
                                   ("  size=%d" % os.path.getsize(p)) if os.path.exists(p) else ""))

    # hash table properties
    hashes = [e["hash"] for e in ipf["entries"]]
    print("  hashes sorted ascending: %s   duplicates: %d"
          % (hashes == sorted(hashes), len(hashes) - len(set(hashes))))

    # per-volume bounds sanity: local+size <= volume size
    bad = []
    for e in ipf["entries"]:
        p = part_path(pak_path, e["vol"])
        if not os.path.exists(p):
            bad.append((e["index"], "no volume"))
            continue
        if e["local"] + e["size"] > os.path.getsize(p):
            bad.append((e["index"], "overrun %d" % (e["local"] + e["size"])))
    print("  out-of-bounds entries: %d %s" % (len(bad), bad[:5] if bad else ""))

    # contiguity of local offsets within each volume
    for v in sorted(vols):
        seq = sorted((e["local"], e["size"]) for e in ipf["entries"] if e["vol"] == v)
        contiguous = all(seq[i][0] + seq[i][1] == seq[i + 1][0] for i in range(len(seq) - 1))
        print("    p%02d: entries=%d, sorted-contiguous=%s" % (v, len(seq), contiguous))

    # classification
    kinds = Counter()
    z0_samples = []
    for e in ipf["entries"]:
        p = part_path(pak_path, e["vol"])
        if not os.path.exists(p):
            kinds["no-volume"] += 1
            continue
        kind, sig = entry_class(p, e["local"], e["size"])
        if kind == "Z0":
            kinds["Z0"] += 1
            if len(z0_samples) < 3:
                info = probe_z0(p, e["local"], e["size"])
                info["entry"] = e
                z0_samples.append(info)
        elif kind == "Z1":
            kinds["Z1"] += 1
        elif kind.startswith("raw:"):
            kinds["raw/" + detect_filetype(sig)] += 1
        else:
            kinds[kind] += 1
    print("  entry kinds: %s" % dict(kinds))

    for info in z0_samples:
        e = info["entry"]
        p = part_path(pak_path, e["vol"])
        ok, outlen, head = try_inflate(p, e["local"], e["size"], 10)
        size_ok = "n/a"
        crc_ok = "n/a"
        if ok:
            blob = read(p, e["local"] + 10, e["size"] - 10)
            try:
                out = zlib.decompressobj(-15).decompress(blob)
                size_ok = "OK" if len(out) == info["original_size"] else "MISMATCH"
                crc_ok = "OK" if (zlib.crc32(out) & 0xFFFFFFFF) == info["crc32"] else "MISMATCH"
            except zlib.error:
                size_ok = crc_ok = "inflate-failed"
        print("    Z0 entry#%d: hdr=%s" % (e["index"], info["raw"].hex(" ")))
        print("       original_size(BE@2)=%d  crc32(BE@6)=%08X"
              % (info["original_size"], info["crc32"]))
        print("       stored=%d payload=%d  inflate(raw-deflate,-15) ok=%s outlen=%d "
              "[size %s, crc %s] head=%r"
              % (e["size"], e["size"] - 10, ok, outlen, size_ok, crc_ok, head[:16]))

    if verbose:
        print("  entries:")
        for e in ipf["entries"]:
            print("   %3d hash=%08X off=%08X vol=%02d local=%9d size=%8d"
                  % (e["index"], e["hash"], e["off_word"], e["vol"], e["local"], e["size"]))


def report_non_ipf(pak_path):
    """Characterise a non-IPF .pak (the 1xx series)."""
    size = os.path.getsize(pak_path)
    with open(pak_path, "rb") as f:
        # sample a few regions to judge whether the file is video/encrypted
        for off in (0, min(size - 16, 4096), min(size - 16, 65536)):
            f.seek(off)
            print("    @%8d: %s" % (off, f.read(16).hex(" ")))
    head = read(pak_path, 0, 4096)
    # count MPEG-PS start codes in the first 4 KiB
    sc = sum(1 for i in range(len(head) - 3) if head[i] == 0 and head[i + 1] == 0
             and head[i + 2] == 1)
    print("    MPEG start codes (00 00 01) in first 4096B: %d" % sc)
    # look for repeating 8/16/32 byte period
    for period in (8, 16, 32, 64, 128):
        if period * 4 > size:
            continue
        blocks = [head[i:i + period] for i in range(0, min(len(head), 2048), period)]
        uniq = len(set(blocks))
        print("    period=%3d : %d/%d distinct blocks in first 2KiB" % (period, uniq, len(blocks)))


def hexdump(path, start, end):
    data = read(path, start, end - start)
    for i in range(0, len(data), 16):
        chunk = data[i:i + 16]
        hexpart = " ".join("%02x" % b for b in chunk)
        asc = "".join(chr(b) if 0x20 <= b < 0x7F else "." for b in chunk)
        print("%08X  %-47s  %s" % (start + i, hexpart, asc))


def main():
    ap = argparse.ArgumentParser()
    ap.add_argument("--pak")
    ap.add_argument("--raw", nargs=2)
    ap.add_argument("--entry", type=int)
    ap.add_argument("-v", "--verbose", action="store_true")
    args = ap.parse_args()

    if args.pak is None:
        ap.error("--pak / --raw / --entry required")

    if args.raw:
        a, b = (int(x, 0) for x in args.raw)
        hexdump(args.pak, a, b)
        return

    if args.entry is not None:
        ipf = parse_ipf(args.pak)
        e = ipf["entries"][args.entry]
        p = part_path(args.pak, e["vol"])
        print("entry#%d hash=%08X vol=p%02d local=%d size=%d"
              % (args.entry, e["hash"], e["vol"], e["local"], e["size"]))
        hexdump(p, e["local"], e["local"] + min(e["size"], 0x100))
        return

    report_pak(args.pak, verbose=args.verbose)


if __name__ == "__main__":
    main()
