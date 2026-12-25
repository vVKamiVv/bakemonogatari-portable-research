# SPDX-License-Identifier: MPL-2.0
"""List the sub-entries of #AMB container files.

Layout (observed): 0x00 "#AMB", 0x04 u32 0x20, 0x0C u32 version(3),
0x10 u32 count, 0x14 u32 table offset; table entries are 16 bytes:
u32 offset, u32 size, s32 flag, u32 pad.
"""
import struct
import sys
from pathlib import Path


def entries(data):
    assert data[:4] == b"#AMB", "not an AMB file"
    count, table = struct.unpack_from("<II", data, 0x10)
    for i in range(count):
        off, size, flag, _ = struct.unpack_from("<IIiI", data, table + i * 16)
        yield i, off, size, flag, data[off:off + 4]


def main():
    for path in sys.argv[1:]:
        data = Path(path).read_bytes()
        magics = {}
        for _, off, size, flag, magic in entries(data):
            key = magic.decode("ascii", "replace") if magic[:1] == b"#" else magic.hex()
            magics[key] = magics.get(key, 0) + 1
        n = sum(magics.values())
        print(f"{Path(path).name} {len(data)} entries={n} " + " ".join(f"{k}x{v}" for k, v in sorted(magics.items(), key=lambda x: -x[1])[:6]))


if __name__ == "__main__":
    main()
