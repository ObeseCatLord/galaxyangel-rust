#!/usr/bin/env python3
# -*- coding: utf-8 -*-
"""probe_rat.py -- read-only probe / decoder for the Galaxy Angel ``.rat`` format.

Purpose
-------
``.rat`` is **not** a raster image format.  It is a *scene description*: a
header, a table of 56-byte object records (each naming a ``.tbm`` / ``.t32``
texture that lives in the same container), and a set of keyframe tracks.
Pixels come from the referenced textures, decoded with the T32/TBM rules
already documented in ``docs/03-图像格式规格.md``.

This tool NEVER writes into ``D:\\ga\\Dat``.  It only reads bytes from the
container volumes, and writes PNGs (when asked) under a directory you pass
explicitly -- by default ``target/rat_probe``.

Usage
-----
    # full report across every RAT payload in gadat032 / gadat042
    python tools/probe_rat.py --scan

    # one payload, decoded straight from the container (no unpack to disk)
    python tools/probe_rat.py --pak 32 --name ptscr00.rat

    # decode a scene to PNG at a given keyframe time
    python tools/probe_rat.py --pak 32 --name ptscr00.rat --frame 25 --png

    # analyse an already-extracted .rat on disk
    python tools/probe_rat.py --file path/to/ptscr00.rat

Format summary (see docs/28-rat格式.md for the evidence)
--------------------------------------------------------
    off  size  type      field
    0x00   4   char[4]   magic "RAT "
    0x04   2   u16 LE    fps              (60 in all 958 samples)
    0x06   2   u16 LE    state16          (bit0 used: 68/958 are 1)
    0x08   4   u32 LE    frame            (total tick length)
    0x0C   2   u16 LE    fadeIn ticks
    0x0E   2   u16 LE    fadeOut / end tick  (0 => frame-1)
    0x10   4   u32 LE    priority
    0x14   4   u32 LE    object count N
    0x18  56*N  record   object records
    ...   8+40*K per object  keyframe track

Object record (56 bytes) -- field names confirmed against the decompilation of
``CGRatObj::Open`` (each field is stored into the object struct in this order)
and cross-checked with the sibling Xbox implementation in
``E:\\GalaxyAngelXbox\\Transformer\\PRT.cs``:
    0x00  32  char[32]  texture file name, NUL padded
    0x20   4  i32 LE    lParent  group/parent object index (-1 = none)
    0x24   4  i32 LE    lMaster  copy source object index (-1 = open by name)
    0x28   4  u32 LE    state    flags (0x3000 family)
    0x2C   4  i32 LE    buttonID (-1 = not a button)
    0x30   4  i32 LE    centerX  rotation centre, texture-local (== w/2)
    0x34   4  i32 LE    centerY  rotation centre, texture-local (== h/2)

Keyframe track (per object, in serial order):
    0x00   4  u32 LE    object index
    0x04   4  u32 LE    key count K
    0x08  40*K         keyframes, each:
        +0x00  4  i32 LE  pos      tick
        +0x04  4  u32 LE  diffuse  0xAARRGGBB
        +0x08  4  i32 LE  yaw      (0 in 44821/44833 keys)
        +0x0C  4  i32 LE  pitch    (0 in 44825/44833 keys)
        +0x10  4  i32 LE  roll     (0 in 35419/44833 keys)
        +0x14  4  i32 LE  stretchX percent, 100 = 1:1
        +0x18  4  i32 LE  stretchY percent, 100 = 1:1
        +0x1C  4  i32 LE  soundID  (-1 in 44807/44833 keys)
        +0x20  4  i32 LE  ptX      anchor, TOP-LEFT corner of the sprite
        +0x24  4  i32 LE  ptY      anchor, TOP-LEFT corner of the sprite

Verification: parsing every RAT payload in gadat032/gadat042 with exactly this
layout consumes the file to the last byte (958/958 exact, no slack).

Reference: ``Iks2DGrp.dll!CGRatObj::Open`` at file offset 0x142D0 (loaded at
0x620942D0).  Reverse-engineered via headless IDA 9.1 -- see docs/28 §7.
"""

import argparse
import os
import struct
import sys
import zlib
from collections import Counter

DAT = r"D:\ga\Dat"
DEFAULT_OUT = os.path.join(os.path.dirname(os.path.dirname(os.path.abspath(__file__))),
                           "target", "rat_probe")

# Container ids that actually hold RAT payloads (docs/03 §1.3, re-verified here).
RAT_PAKS = (32, 42)


# --------------------------------------------------------------------------
# container access (read only) -- mirrors tools/probe_hub.py
# --------------------------------------------------------------------------
def filehash(s):
    """Name -> 32-bit container key.  See docs/03 §6.5."""
    s = s.lower().encode("latin1")
    v2 = 0
    v3 = 0
    for c in s:
        v2 = (c + (v2 << 8)) % 0xFFF9D7
        v3 = (v3 + c) & 0xFF
    return (v2 | (v3 << 24)) & 0xFFFFFFFF


_INDEX_CACHE = {}


def parse_ipf(paknum):
    """Parse gadatNNN.pak's IPF index -> {hash: (vol, offset, stored_size)}."""
    if paknum in _INDEX_CACHE:
        return _INDEX_CACHE[paknum]
    path = os.path.join(DAT, "gadat%03d.pak" % paknum)
    with open(path, "rb") as f:
        raw = f.read()
    if raw[:4] != b"IPF ":
        raise ValueError("%s is not an IPF index" % path)
    count = struct.unpack_from("<I", raw, 4)[0]
    ents = {}
    for i in range(count):
        h, o, s = struct.unpack_from("<III", raw, 8 + 12 * i)
        if h == 0:
            continue
        ents[h] = (o >> 28, o & 0x0FFFFFFF, s)
    _INDEX_CACHE[paknum] = ents
    return ents


def read_payload(paknum, vol, off, size):
    """Read one entry's bytes from its data volume and undo the Z0 wrapper."""
    path = os.path.join(DAT, "gadat%03d.p%02d" % (paknum, vol))
    with open(path, "rb") as f:
        f.seek(off)
        raw = f.read(size)
    if raw[:2] == b"Z0":
        if len(raw) < 10:
            raise ValueError("truncated Z0 block")
        return zlib.decompressobj(-15).decompress(raw[10:])
    return raw


def load(paknum, name):
    """Fetch a named asset from a container; None when absent."""
    ents = parse_ipf(paknum)
    key = filehash(name)
    if key not in ents:
        return None
    vol, off, size = ents[key]
    return read_payload(paknum, vol, off, size)


def iter_rat_payloads(paknums=RAT_PAKS):
    """Yield (paknum, hash, bytes) for every RAT payload in the containers."""
    for paknum in paknums:
        for h, (vol, off, size) in parse_ipf(paknum).items():
            try:
                b = read_payload(paknum, vol, off, size)
            except Exception:
                continue
            if len(b) >= 24 and b[:4] == b"RAT ":
                yield paknum, h, b


# --------------------------------------------------------------------------
# .rat parsing
# --------------------------------------------------------------------------
HEADER_FMT = "<4sHHIHHII"          # magic,fps,state16,frame,fadeIn,fadeOut,prio,nobj
HEADER_SIZE = 0x18
OBJ_FMT = "<32s6i"
OBJ_SIZE = 56
KEY_FMT = "<10i"
KEY_SIZE = 40

KEY_FIELDS = ("pos", "diffuse", "yaw", "pitch", "roll",
              "stretchX", "stretchY", "soundID", "ptX", "ptY")


class RatError(Exception):
    pass


def parse_rat(b):
    """Parse a RAT payload into a dict.  Raises RatError if it does not tile."""
    if len(b) < HEADER_SIZE or b[:4] != b"RAT ":
        raise RatError("not a RAT payload")
    magic, fps, state16, frame, fade_in, fade_out, prio, nobj = \
        struct.unpack_from(HEADER_FMT, b, 0)
    hdr = dict(magic=magic, fps=fps, state16=state16, frame=frame,
               fade_in=fade_in, fade_out=fade_out, priority=prio, num_objects=nobj)

    o = HEADER_SIZE
    if o + OBJ_SIZE * nobj > len(b):
        raise RatError("object table runs past EOF")
    objs = []
    for i in range(nobj):
        raw_name, parent, master, state, button, cx, cy = struct.unpack_from(OBJ_FMT, b, o)
        objs.append(dict(index=i,
                         name=raw_name.split(b"\x00")[0].decode("latin1", "replace"),
                         lParent=parent, lMaster=master, state=state,
                         buttonID=button, centerX=cx, centerY=cy,
                         keys=[]))
        o += OBJ_SIZE

    for i in range(nobj):
        if o + 8 > len(b):
            raise RatError("track header runs past EOF at object %d" % i)
        owner, nk = struct.unpack_from("<II", b, o)
        o += 8
        if o + KEY_SIZE * nk > len(b):
            raise RatError("keys run past EOF at object %d" % i)
        for k in range(nk):
            vals = struct.unpack_from(KEY_FMT, b, o + KEY_SIZE * k)
            objs[i]["keys"].append(dict(zip(KEY_FIELDS, vals)))
        objs[i]["track_owner"] = owner
        o += KEY_SIZE * nk

    if o != len(b):
        raise RatError("parse ended at 0x%X, file is 0x%X (%d slack bytes)"
                       % (o, len(b), len(b) - o))
    hdr["objects"] = objs
    return hdr


def key_at(keys, t):
    """Last keyframe at or before tick t (no interpolation)."""
    if not keys:
        return None
    cur = keys[0]
    for k in keys:
        if k["pos"] <= t:
            cur = k
        else:
            break
    return cur


# --------------------------------------------------------------------------
# texture decoding (T32 / TBM) -- restates docs/03 §3.5 and §4.3
# --------------------------------------------------------------------------
def decode_texture(b):
    """Decode a T32/TBM payload to a PIL RGBA image, or None if not a texture."""
    if b is None or len(b) < 0x30:
        return None
    magic = b[:4]
    if magic == b"TBM ":
        w, h, nt, color_bits = struct.unpack_from("<IIII", b, 0x14)
        bpp = color_bits // 8
        table = 0x28
    elif magic in (b"T32 ", b"4444", b"1555"):
        w, h, nt = struct.unpack_from("<III", b, 0x14)
        bpp = 4 if magic == b"T32 " else 2
        table = 0x20
    else:
        return None
    if bpp not in (2, 3, 4) or table + 4 * nt > len(b):
        return None

    try:
        from PIL import Image
    except ImportError:
        raise RatError("Pillow is required for --png")

    img = Image.new("RGBA", (w, h), (0, 0, 0, 0))
    px = img.load()
    for i in range(nt):
        off = struct.unpack_from("<I", b, table + 4 * i)[0]
        if off + 16 > len(b):
            continue
        x, y, bw, bh = struct.unpack_from("<iiii", b, off)
        pitch = (bw * bpp + 3) & ~3
        base = off + 16
        for r in range(bh):
            rp = base + r * pitch
            if rp + bw * bpp > len(b):
                break
            Y = y + r
            if not 0 <= Y < h:
                continue
            for c in range(bw):
                X = x + c
                if not 0 <= X < w:
                    continue
                q = rp + c * bpp
                if bpp == 4:                      # T32 : B,G,R,A
                    px[X, Y] = (b[q + 2], b[q + 1], b[q], b[q + 3])
                elif bpp == 3:                    # TBM colorBits=24 : B,G,R
                    px[X, Y] = (b[q + 2], b[q + 1], b[q], 255)
                else:                             # 16bpp : A1R5G5B5
                    v = b[q] | (b[q + 1] << 8)
                    a = 255 if (v >> 15) & 1 else 0
                    rr, gg, bb = (v >> 11) & 31, (v >> 6) & 31, (v >> 1) & 31
                    px[X, Y] = ((rr << 3) | (rr >> 2),
                                (gg << 3) | (gg >> 2),
                                (bb << 3) | (bb >> 2), a)
    return img


def render(rat, paknum, t=0, out_path=None):
    """Composite a RAT scene onto a 640x480 canvas at tick ``t``.

    Anchors are treated as the top-left corner (see docs/28 §5 for the debate
    and the evidence).  Scale is a percentage.  Returns the PIL image.
    """
    from PIL import Image

    canvas = Image.new("RGBA", (640, 480), (0, 0, 0, 255))
    log = []
    for ob in rat["objects"]:
        raw = load(paknum, ob["name"])
        tex = decode_texture(raw)
        if tex is None:
            log.append("%-13s  (not a texture: %s)" % (ob["name"], (raw[:4] if raw else b"")))
            continue
        k = key_at(ob["keys"], t)
        if k is None:
            log.append("%-13s  (no keyframes)" % ob["name"])
            continue
        w, h = tex.size
        if k["stretchX"] != 100 or k["stretchY"] != 100:
            nw = max(1, w * k["stretchX"] // 100)
            nh = max(1, h * k["stretchY"] // 100)
            tex = tex.resize((nw, nh))
        alpha = (k["diffuse"] >> 24) & 0xFF
        if alpha != 255 and tex.mode == "RGBA":
            # alpha 0 is a genuine "invisible at this tick", not "unset".
            tex = tex.copy()
            tex.putalpha(tex.getchannel("A").point(lambda v: v * alpha // 255))
        x, y = k["ptX"], k["ptY"]
        canvas.alpha_composite(tex, (x, y))
        log.append("%-13s  %3dx%-3d key t=%-4d stretch=(%d,%d) pt=(%d,%d) diffuse=%08X"
                   % (ob["name"], w, h, k["pos"], k["stretchX"], k["stretchY"],
                      x, y, k["diffuse"] & 0xFFFFFFFF))
    if out_path:
        canvas.save(out_path)
    return canvas, log


# --------------------------------------------------------------------------
# reports
# --------------------------------------------------------------------------
def report_one(b, paknum, label, frame, want_png, outdir):
    rat = parse_rat(b)
    print("=" * 78)
    print("%s  (%d bytes, pak %d)" % (label, len(b), paknum))
    print("  magic=%r fps=%d state16=0x%04X frame=%d fade_in=%d fade_out=%d priority=%d"
          % (rat["magic"], rat["fps"], rat["state16"], rat["frame"],
             rat["fade_in"], rat["fade_out"], rat["priority"]))
    print("  objects=%d" % rat["num_objects"])
    for ob in rat["objects"]:
        k = key_at(ob["keys"], frame)
        print("   obj%-2d %-14s lParent=%-3d lMaster=%-3d state=0x%04X buttonID=%d "
              "center=(%d,%d) keys=%d"
              % (ob["index"], ob["name"], ob["lParent"], ob["lMaster"], ob["state"] & 0xFFFFFFFF,
                 ob["buttonID"], ob["centerX"], ob["centerY"], len(ob["keys"])))
        for kk in ob["keys"]:
            mark = "->" if k is kk else "  "
            print("      %s t=%-4d diffuse=%08X yaw/pitch/roll=(%d,%d,%d) stretch=(%d,%d) sound=%d pt=(%d,%d)"
                  % (mark, kk["pos"], kk["diffuse"] & 0xFFFFFFFF,
                     kk["yaw"], kk["pitch"], kk["roll"],
                     kk["stretchX"], kk["stretchY"], kk["soundID"],
                     kk["ptX"], kk["ptY"]))
    img, log = render(rat, paknum, frame)
    print("  --- composite at tick %d ---" % frame)
    for line in log:
        print("   " + line)
    if want_png:
        os.makedirs(outdir, exist_ok=True)
        stem = os.path.splitext(os.path.basename(label))[0]
        path = os.path.join(outdir, "%s_f%d.png" % (stem, frame))
        img.save(path)
        print("  saved %s (%dx%d)" % (path, img.size[0], img.size[1]))


def scan(paknums=RAT_PAKS):
    """Full statistical pass: prove the layout tiles every payload exactly."""
    n = 0
    bad = 0
    fps = Counter()
    nobj = Counter()
    nkeys = 0
    field = {f: Counter() for f in KEY_FIELDS}
    scale_pairs = Counter()
    for paknum, h, b in iter_rat_payloads(paknums):
        n += 1
        try:
            rat = parse_rat(b)
        except RatError as e:
            bad += 1
            if bad <= 5:
                print("  MISMATCH pak%d hash=%08X: %s" % (paknum, h, e))
            continue
        fps[rat["fps"]] += 1
        nobj[rat["num_objects"]] += 1
        for ob in rat["objects"]:
            for k in ob["keys"]:
                nkeys += 1
                for f in KEY_FIELDS:
                    field[f][k[f]] += 1
                scale_pairs[(k["stretchX"], k["stretchY"])] += 1
    print("RAT payloads: %d   parse-exact: %d   mismatch: %d" % (n, n - bad, bad))
    print("fps values: %s" % fps.most_common(4))
    print("object counts (top): %s" % nobj.most_common(8))
    print("keyframes total: %d" % nkeys)
    for f in KEY_FIELDS:
        c = field[f]
        print("  key.%-9s %4d distinct   top: %s" % (f, len(c), c.most_common(4)))
    print("  (stretchX,stretchY) equal in %d / %d keys"
          % (sum(v for (a, b2), v in scale_pairs.items() if a == b2), nkeys))


def main():
    ap = argparse.ArgumentParser(description="Read-only probe for the .rat scene format")
    ap.add_argument("--scan", action="store_true", help="statistics over every RAT payload")
    ap.add_argument("--pak", type=int, default=32, help="container number (default 32)")
    ap.add_argument("--name", help="asset name, e.g. ptscr00.rat")
    ap.add_argument("--file", help="analyse an already-extracted .rat on disk")
    ap.add_argument("--frame", type=int, default=0, help="tick to composite at")
    ap.add_argument("--png", action="store_true", help="write the composite PNG")
    ap.add_argument("--outdir", default=DEFAULT_OUT, help="PNG output directory")
    args = ap.parse_args()

    if args.scan:
        scan()
        return

    if args.file:
        with open(args.file, "rb") as f:
            b = f.read()
        report_one(b, args.pak, args.file, args.frame, args.png, args.outdir)
        return

    if not args.name:
        ap.error("--scan, --name or --file is required")

    b = load(args.pak, args.name)
    if b is None:
        ap.error("%s not found in gadat%03d" % (args.name, args.pak))
    report_one(b, args.pak, args.name, args.frame, args.png, args.outdir)


if __name__ == "__main__":
    main()

