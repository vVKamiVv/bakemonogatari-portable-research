# SPDX-License-Identifier: MPL-2.0
"""Hardlink extracted CPK files into sorted/<group>/<type>/ using only data-backed facts.

- group: the CPK's own GTOC group (Fdata.Child is a row in the ID-sorted ITOC).
- type: file extension guessed by the patch tool (magic bytes).
- char: for .amo models, the dominant 3-letter bone-name prefix (e.g. BLK_HEAD).
Files keep their ID names. Writes sorted/index.csv.

With a names CSV (from name_map.py), named files go to their original path and
the rest to _unnamed/<group>/<type>/.

Usage: python sort_files.py <cpk_extract_dir> <gtoc.json or -> <out_dir> [names.csv]
"""
import collections
import csv
import json
import os
import re
import sys

TYPES = {
    "adx": "audio", "amm": "motion", "pmf": "movie", "ama": "sprite_layout",
    "amt": "texture", "amo": "model", "bsk": "skeleton", "amc": "camera",
    "amb": "bundle", "ame": "effect", "phd": "sound_bank", "bin": "bin", "png": "png",
}
BONE = re.compile(rb"\b([A-Z]{3})_[A-Z][A-Z0-9_]{2,}")


def groups(gtocfile, ids):
    if gtocfile == "-":
        return {}
    d = json.load(open(gtocfile, encoding="utf-8"))
    g, f = d["Gdata"][2:], d["Fdata"]  # rows 0-1 are the empty/root nodes
    starts = [x["Child"] for x in g] + [len(f)]
    out = {}
    for grp, a, b in zip(g, starts, starts[1:]):
        for i in range(a, b):
            row = f[i]["Child"]
            if row >= 0:
                assert ids[row] not in out, f"ID {ids[row]} in two groups"
                out[ids[row]] = grp["Gname"]
    assert len(out) == len(ids), f"{len(ids) - len(out)} files without a group"
    return out


def bone_char(path):
    counts = collections.Counter(BONE.findall(open(path, "rb").read()))
    return counts.most_common(1)[0][0].decode() if counts else ""


def main(src, gtocfile, dst, namesfile=None):
    files = sorted(os.listdir(src))
    ids = [int(f[2:7]) for f in files]
    grp = groups(gtocfile, ids)
    names = {}
    if namesfile:  # from name_map.py: verified original paths go to their real place
        names = {int(r["id"]): r["name"] for r in csv.DictReader(open(namesfile, encoding="utf-8"))}
    rows = []
    for fid, name in zip(ids, files):
        ext = name.rsplit(".", 1)[1]
        kind = TYPES.get(ext, ext)
        char = bone_char(os.path.join(src, name)) if ext == "amo" else ""
        if fid in names:
            rel = names[fid]
        else:
            rel = os.path.join("_unnamed" if names else "", grp.get(fid, ""), kind, char, name)
        out = os.path.join(dst, rel)
        os.makedirs(os.path.dirname(out), exist_ok=True)
        if not os.path.exists(out):
            os.link(os.path.join(src, name), out)
        rows.append([fid, ext, grp.get(fid, ""), kind, char, os.path.getsize(out), rel.replace(os.sep, "/")])
    with open(os.path.join(dst, "index.csv"), "w", newline="", encoding="utf-8") as f:
        w = csv.writer(f)
        w.writerow(["id", "ext", "group", "type", "char", "size", "path"])  # path = original name when known
        w.writerows(rows)
    print(len(rows), "files ->", dst)


if __name__ == "__main__":
    main(*sys.argv[1:5])
