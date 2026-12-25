# SPDX-License-Identifier: MPL-2.0
"""Map file IDs to original paths.

The game's name-list files (u32 count, then u32 len + path) run parallel to
u32 ID arrays inside the decrypted EBOOT. For each list we find every place in
the EBOOT where an ID array of the same length matches it: every entry's file
type must agree with the path's extension, and repeated paths must repeat IDs.
A name is accepted only if all matches give it the same ID.

Usage: python name_map.py <cpk_extract_dir> <EBOOT_dec.BIN> <out.csv> [gtoc.json]
"""
import collections
import csv
import os
import struct
import sys

TEXT_FILEOFF = 0xC0  # first ELF segment: file offset 0xC0 loads at address 0 (relocatable PRX)
REGISTRY = (0x174ED4, 0x175024)  # file range of the game's 84-entry table of pointers to ID arrays (found in Ghidra)
MOTION_BLOCK = 0x171648  # first motion ID array in this game's EBOOT (after 21 unrelated IDs at 0x1715f4)
KNOWN = {"adx", "amm", "pmf", "ama", "amt", "amo", "bsk", "amc", "amb", "ame", "phd", "png"}


def read_list(data):
    """Return the paths of a name-list file, or None if it isn't one."""
    if len(data) < 12 or data[8:12] not in (b"rom/", b"Targ"):  # some lists use "Target/rom/..."
        return None
    n, pos, out = struct.unpack_from("<I", data)[0], 4, []
    for _ in range(n):
        if pos + 4 > len(data):
            return None
        size = struct.unpack_from("<I", data, pos)[0]
        out.append(data[pos + 4:pos + 4 + size].split(b"\0")[0].decode("ascii").removeprefix("Target/"))
        pos += 4 + size
    return out if pos == len(data) else None


def wild(name):
    return "." not in name  # placeholders like DUMMY_VOICE_FILE: any value, never named


def fits(name, ext):
    want = name.rsplit(".", 1)[-1].lower()
    return ext == want if want in KNOWN else ext == "bin"


GROUPS = {}  # id -> CPK GTOC group, filled in main if a groups json is given


def group_ok(name, w):
    """rom/sound/voice/<chr>/... must be a file of the CPK's <chr> group (holds for all 4009
    character voices in the unique 4020-entry list; voice/fire/ is in bgm, so only real groups)."""
    parts = name.split("/")
    if not name.startswith("rom/sound/voice/") or parts[3] not in set(GROUPS.values()):
        return True
    return GROUPS.get(w) == parts[3]


def ok(names, ids, ext):
    return all(wild(nm) or (w in ext and fits(nm, ext[w]) and group_ok(nm, w)) for nm, w in zip(names, ids))


def matches(names, words, ext):
    n = len(names)
    for p in range(len(words) - n + 1):
        ids = words[p:p + n]
        if not ok(names, ids, ext):
            continue
        seen = {}
        if all(wild(nm) or seen.setdefault(nm, w) == w for nm, w in zip(names, ids)):
            yield p * 4, ids


def edge(words, p, n):
    """True if words[p:p+n] neither continues the ID before it nor runs on into the ID after it."""
    return words[p] != words[p - 1] + 1 and words[p + n] != words[p + n - 1] + 1


def main(src, eboot, outfile, groupsfile=None):
    ext = {int(f[2:7]): f.rsplit(".", 1)[1] for f in os.listdir(src)}
    if groupsfile:  # the GTOC json from gtoc_dump.py
        sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
        from sort_files import groups
        GROUPS.update(groups(groupsfile, sorted(ext)))
    data = open(eboot, "rb").read()
    words = list(struct.unpack(f"<{len(data) // 4}I", data[:len(data) // 4 * 4]))
    pointers = set(words[REGISTRY[0] // 4:REGISTRY[1] // 4])
    lists = {}
    for fid, e in ext.items():
        if e == "bin":
            names = read_list(open(os.path.join(src, f"ID{fid:05d}.bin"), "rb").read())
            if names:
                lists[fid] = names
    found = collections.defaultdict(set)  # name -> {(id, list, offset)}
    unmatched = []
    ambiguous = []
    for lid, names in sorted(lists.items()):
        hits = list(matches(names, words, ext))
        if len(hits) > 1:
            # A real ID array is one the game points to: its file-load registry
            # (e.g. 0x174e14..) holds pointers to array starts.
            pointed = [(off, ids) for off, ids in hits if off - TEXT_FILEOFF in pointers]
            if len(pointed) == 1:
                hits = pointed
        if len(hits) > 1:
            # Same-type lists fit anywhere inside a run of that type; a real array
            # starts and ends where consecutive IDs break (packed folders are contiguous).
            hits = [(off, ids) for off, ids in hits if edge(words, off // 4, len(names))]
            if len(hits) != 1:
                ambiguous.append((lid, len(names), len(hits), names[0]))
                continue
        if not hits:
            unmatched.append((lid, len(names), names[0]))
        for off, ids in hits:
            for nm, w in zip(names, ids):
                if not wild(nm):
                    found[nm].add((w, lid, off))
    # Motion lists all fit anywhere among motion IDs, so tile the motion block instead:
    # lists in file-ID order, back to back, each with run breaks at both ends. Lists that
    # don't fit are costume variants reusing other files. The tiling must end exactly where
    # the independently matched model list (ID08086) starts.
    p, motion = MOTION_BLOCK // 4, {a[0] for a in ambiguous if "/MOTION/" in a[3]}
    for lid in sorted(motion):
        names = lists[lid]
        ids = words[p:p + len(names)]
        if ok(names, ids, ext) and edge(words, p, len(names)):
            for nm, w in zip(names, ids):
                found[nm].add((w, lid, p * 4))
            p += len(names)
    assert any(lid == 8086 and off == p * 4 for nm, h in found.items() for _, lid, off in h), "motion tiling did not end at the model list"
    ambiguous = [a for a in ambiguous if a[0] not in motion]
    rows, conflicts = [], 0
    for nm, hits in sorted(found.items()):
        if len({w for w, _, _ in hits}) > 1:
            conflicts += 1
            continue
        w, lid, off = min(hits)
        rows.append([w, nm, lid, hex(off)])
    with open(outfile, "w", newline="", encoding="utf-8") as f:
        csv.writer(f).writerows([["id", "name", "list_id", "eboot_offset"]] + sorted(rows))
    named = {r[0] for r in rows}
    print(f"lists {len(lists)}, unmatched lists {len(unmatched)}, names {len(found)}, "
          f"conflicting names {conflicts}, accepted {len(rows)}, distinct IDs named {len(named)} of {len(ext)}")
    for u in unmatched:
        print("  no match:", u)
    for a in ambiguous:
        print("  ambiguous (list, size, edge hits, first):", a)


if __name__ == "__main__":
    main(*sys.argv[1:5])
