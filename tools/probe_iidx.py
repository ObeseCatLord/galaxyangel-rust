#!/usr/bin/env python3
# -*- coding: utf-8 -*-
"""
probe_iidx.py -- read-only probe for the IIDX payload block.

The IPF container only stores a 32-bit name hash per entry.  The payload of the
small "index" entries, however, is an IIDX block that contains BOTH a 32-bit
tag and a plaintext string pool.  That gives us (hash, candidate string) pairs
we can use to test hash functions -- without ever unpacking anything to disk.

Usage:
    python tools/probe_iidx.py pairs          # harvest (tag, strings) pairs
    python tools/probe_iidx.py hashtest       # test hash functions on them
    python tools/probe_iidx.py dump N         # hexdump entry N of gadat000
"""

import glob
import os
import struct
import sys
import zlib

DAT = r"D:\ga\Dat"


def load_index(pak):
    raw = open(pak, "rb").read()
    if raw[:4] != b"IPF ":
        return None
    n = struct.unpack_from("<I", raw, 4)[0]
    return [struct.unpack_from("<III", raw, 8 + 12 * i) for i in range(n)]


def read_payload(pak, off_word, size):
    """Read one entry's bytes from its split volume. Returns None if unusable."""
    part = "%s.p%02d" % (os.path.splitext(pak)[0], off_word >> 28)
    loc = off_word & 0x0FFFFFFF
    if not os.path.exists(part):
        return None
    with open(part, "rb") as f:
        f.seek(loc)
        raw = f.read(size)
    if len(raw) < size:
        return None
    if raw[:2] == b"Z0":
        try:
            return zlib.decompressobj(-15).decompress(raw[10:])
        except zlib.error:
            return None
    return raw


def cstr(buf, off):
    end = buf.find(b"\x00", off)
    if end < 0:
        return None
    try:
        return buf[off:end].decode("ascii")
    except UnicodeDecodeError:
        return None


def parse_iidx(buf):
    """Parse an IIDX block. Returns dict or None.

    Layout (measured, see docs):
        0x00 'IIDX'          0x04 version (=1)
        0x08 tag (u32)       0x0C flags (0)
        0x10 record count N
        0x14 N * 20-byte records {tag, tag|0x80000000, link, a, b}
        then, for each record, a variable run: u32 lengths + NUL-terminated pool
    """
    if len(buf) < 0x14 or buf[:4] != b"IIDX":
        return None
    tag = struct.unpack_from("<I", buf, 8)[0]
    if struct.unpack_from("<I", buf, 4)[0] != 1:
        return None
    count = struct.unpack_from("<I", buf, 16)[0]
    if not (0 < count < 64) or 0x14 + 20 * count > len(buf):
        return None
    recs = []
    for i in range(count):
        b = 0x14 + 20 * i
        f = list(struct.unpack_from("<IIIII", buf, b))
        recs.append({"tag": f[0], "tag_hi": f[1], "link": f[2],
                     "a": f[3], "b": f[4]})
    # After the records comes a u32 length table (one entry per record, written
    # per-record and therefore interleaved), then the NUL-terminated string
    # pool.  Measured layout for count == N:
    #     records: 0x14 .. 0x14+20N
    #     lengths: u32 * N immediately after the records
    #     pool:    remaining bytes, NUL-separated
    pool = []
    pos = 0x14 + 20 * count
    len_tbl_end = pos + 4 * count
    if len_tbl_end <= len(buf):
        lens = list(struct.unpack_from("<%dI" % count, buf, pos))
        pool_start = len_tbl_end
    else:
        lens = []
        pool_start = pos
    s = pool_start
    while s < len(buf):
        t = cstr(buf, s)
        if t is None or t == "":
            break
        pool.append(t)
        s += len(t) + 1
    return {"tag": tag, "count": count, "records": recs, "lens": lens,
            "pool": pool, "pool_off": pool_start, "len": len(buf)}


def harvest(paks=None):
    """Return [(tag, [strings])] from every IIDX-looking entry."""
    pairs = []
    pak_list = paks or sorted(glob.glob(os.path.join(DAT, "gadat0*.pak")))
    for pak in pak_list:
        es = load_index(pak)
        if es is None:
            continue
        for i, (h, off, size) in enumerate(es):
            if size < 0x14 or size > 1 << 20:
                continue
            buf = read_payload(pak, off, size)
            if not buf:
                continue
            info = parse_iidx(buf)
            if info:
                pairs.append((info["tag"], info["pool"],
                              os.path.basename(pak), i))
    return pairs


# ---------------------------------------------------------------- hash funcs
def fnv1_32(data, seed=0x811C9DC5):
    h = seed
    for b in data:
        h = (h * 0x01000193) & 0xFFFFFFFF
        h ^= b
    return h


def fnv1a_32(data, seed=0x811C9DC5):
    h = seed
    for b in data:
        h ^= b
        h = (h * 0x01000193) & 0xFFFFFFFF
    return h


def djb2(data, seed=5381):
    h = seed
    for b in data:
        h = ((h * 33) + b) & 0xFFFFFFFF
    return h


def djb2_xor(data, seed=5381):
    h = seed
    for b in data:
        h = ((h * 33) ^ b) & 0xFFFFFFFF
    return h


def sdbm(data, seed=0):
    h = seed
    for b in data:
        h = (b + (h << 6) + (h << 16) - h) & 0xFFFFFFFF
    return h


def crc32(data):
    return zlib.crc32(data) & 0xFFFFFFFF


def crc32_le_str(data):
    return int.from_bytes(zlib.crc32(data).to_bytes(4, "big"), "little")


HASHES = {
    "fnv1": fnv1_32, "fnv1a": fnv1a_32, "djb2": djb2,
    "djb2_xor": djb2_xor, "sdbm": sdbm, "crc32": crc32,
    "crc32_bswap": crc32_le_str,
}


def hashtest():
    pairs = harvest()
    print("harvested %d IIDX blocks" % len(pairs))
    ok = 0
    total = 0
    for tag, pool, pak, idx in pairs:
        for s in pool:
            if not s:
                continue
            total += 1
            hit = [n for n, fn in HASHES.items()
                   if fn(s.encode("ascii", "ignore")) == tag]
            if hit:
                ok += 1
                print("  HIT %s(%r) = %08X  (%s #%d)" % (hit[0], s, tag, pak, idx))
    print("string/tag candidate tests: %d, hits: %d" % (total, ok))
    # also test case variants of the most common pool strings against the tag
    print("\nfirst 10 harvested (tag, pool):")
    for tag, pool, pak, idx in pairs[:10]:
        print("  %08X  %-30s  %s #%d" % (tag, pool, pak, idx))


def dump_entry(pak, n):
    es = load_index(pak)
    h, off, size = es[n]
    buf = read_payload(pak, off, size)
    print("entry %d hash=%08X vol=p%02d local=%d size=%d decoded=%d"
          % (n, h, off >> 28, off & 0x0FFFFFFF, size, len(buf) if buf else -1))
    if not buf:
        return
    for i in range(0, min(len(buf), 512), 16):
        c = buf[i:i + 16]
        print("%06X  %-47s  %s" % (i, " ".join("%02x" % b for b in c),
                                   "".join(chr(b) if 32 <= b < 127 else "." for b in c)))


if __name__ == "__main__":
    cmd = sys.argv[1] if len(sys.argv) > 1 else "pairs"
    if cmd == "pairs":
        ps = harvest()
        for tag, pool, pak, idx in ps:
            print("%08X  %-24s %s #%d" % (tag, "|".join(pool), pak, idx))
        print("total IIDX blocks:", len(ps))
    elif cmd == "hashtest":
        hashtest()
    elif cmd == "dump":
        dump_entry(os.path.join(DAT, "gadat000.pak"), int(sys.argv[2]))
