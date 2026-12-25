# SPDX-License-Identifier: MPL-2.0
"""Dump the GTOC (group table) of a CRI CPK as JSON: groups, file links, attrs.

Usage: python gtoc_dump.py rom.cpk out.json
"""
import json
import sys

from hacktools import common, cpk


def table(utf):
    rows = []
    for r in range(utf.numrows):
        row = {}
        for name in utf.columnlookup:
            v, _, _ = utf.getColumnDataType(r, name)
            row[name] = v.hex() if isinstance(v, bytes) else v
        rows.append(row)
    return rows


def nested(utf, name):
    data, _, _ = utf.getColumnDataType(0, name)
    if not data:
        return []
    s = common.Stream(little=False).__enter__()  # big-endian in-memory, like readUTFData
    s.write(bytes.fromhex(data) if isinstance(data, str) else data)
    s.seek(0)
    return table(cpk.readUTF(s, 0))


def main(cpkfile, outfile):
    c = cpk.readCPK(cpkfile)
    entry = c.getFileEntry("GTOC_HDR")
    with common.Stream(cpkfile, "rb") as f:
        f.seek(entry.fileoffset + 4)
        packet, _, _ = cpk.readUTFData(f)
    info = cpk.readUTF(packet, 0)
    out = {"info": {k: v for k, v in table(info)[0].items() if not isinstance(v, str) or len(v) < 64}}
    for name in ("Gdata", "Fdata", "AttrData"):
        out[name] = nested(info, name)
    with open(outfile, "w", encoding="utf-8") as f:
        json.dump(out, f, indent=1)
    print({k: len(v) for k, v in out.items() if isinstance(v, list)}, out["info"])


if __name__ == "__main__":
    main(sys.argv[1], sys.argv[2])
